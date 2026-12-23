//! `.phh` file → [`Record`].
//!
//! PHH is a TOML document, so the table parse is delegated; the work here is turning the
//! `actions` array of terse command strings into typed [`Step`]s.

use crate::*;
use deuce::*;

/// Namespace for the parse routines.
pub struct Parse;

impl Parse {
    /// Reads and parses one `.phh` file.
    pub fn load(path: impl AsRef<std::path::Path>) -> Result<Record, PhhError> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).map_err(|source| PhhError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Parse::parse(&text, &path.display().to_string()).map_err(|e| PhhError::File {
            path: path.to_path_buf(),
            source: Box::new(e),
        })
    }

    /// Reads and parses every `.phh` file under `root`, recursively.
    ///
    /// Results come back sorted by path so runs are reproducible.
    pub fn load_dir(root: impl AsRef<std::path::Path>) -> Result<Vec<Record>, PhhError> {
        let mut paths = Vec::new();
        Parse::collect(root.as_ref(), &mut paths)?;
        paths.sort();
        paths.iter().map(Parse::load).collect()
    }

    fn collect(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) -> Result<(), PhhError> {
        let io = |source| PhhError::Io {
            path: dir.to_path_buf(),
            source,
        };
        for entry in std::fs::read_dir(dir).map_err(io)? {
            let path = entry.map_err(io)?.path();
            if path.is_dir() {
                Parse::collect(&path, out)?;
            } else if path.extension().is_some_and(|e| e == "phh") {
                out.push(path);
            }
        }
        Ok(())
    }

    /// Parses PHH source text. `source` is a label used in error messages.
    pub fn parse(text: &str, source: &str) -> Result<Record, PhhError> {
        let table = text.parse::<toml::Table>()?;
        let variant = Parse::string(&table, TomlKey::Variant)?;
        let starting_stacks = Parse::amounts(&table, TomlKey::StartingStacks)?;
        let n = starting_stacks.len();
        let actions = table
            .get(TomlKey::Actions.name())
            .and_then(toml::Value::as_array)
            .ok_or(PhhError::Field {
                key: TomlKey::Actions,
                expected: TomlShape::Array,
            })?
            .iter()
            .map(|v| {
                v.as_str().ok_or(PhhError::Element {
                    key: TomlKey::Actions,
                    expected: TomlShape::String,
                })
            })
            .collect::<Result<Vec<_>, PhhError>>()?
            .into_iter()
            .map(|s| Parse::step(s, n))
            .collect::<Result<Vec<_>, PhhError>>()?;
        Ok(Record::new(
            variant,
            Parse::amounts(&table, TomlKey::Antes).unwrap_or_else(|_| vec![0; n]),
            Parse::amounts(&table, TomlKey::BlindsOrStraddles).unwrap_or_else(|_| vec![0; n]),
            table.get("min_bet").and_then(toml::Value::as_integer).unwrap_or(0) as Amount,
            starting_stacks,
            Parse::halves(&table, TomlKey::FinishingStacks).unwrap_or_default(),
            Parse::strings(&table, TomlKey::Players).unwrap_or_default(),
            actions,
            table.get("hand").and_then(toml::Value::as_integer).map(|h| h as u64),
            source.to_string(),
        ))
    }

    /// Parses one action string. `n` bounds the seat index. A bare `sm` is a
    /// muck: the player forfeits without revealing.
    fn step(s: &str, n: usize) -> Result<Step, PhhError> {
        let f = s.split_whitespace().collect::<Vec<_>>();
        match f.as_slice() {
            ["d", "dh", who, cards] => Ok(Step::Deal(Parse::seat(who, n)?, Parse::hole(cards)?)),
            ["d", "db", cards] => Ok(Step::Board(Card::parse(cards)?)),
            [who, "f"] => Ok(Step::Fold(Parse::seat(who, n)?)),
            [who, "cc"] => Ok(Step::CheckCall(Parse::seat(who, n)?)),
            [who, "cbr", amount] => Ok(Step::BetTo(Parse::seat(who, n)?, amount.parse::<Amount>()?)),
            [who, "sm", cards] => Ok(Step::Show(Parse::seat(who, n)?, Parse::hole(cards)?)),
            [who, "sm"] => Ok(Step::Muck(Parse::seat(who, n)?)),
            _ => Err(PhhError::Action(s.to_string())),
        }
    }

    /// `p3` → seat index 2. PHH seats are 1-indexed.
    pub(super) fn seat(who: &str, n: usize) -> Result<usize, PhhError> {
        let index = who
            .strip_prefix('p')
            .ok_or_else(|| PhhError::SeatFormat(who.to_string()))?
            .parse::<usize>()?
            .checked_sub(1)
            .ok_or_else(|| PhhError::SeatFormat(who.to_string()))?;
        if index >= n {
            return Err(PhhError::SeatRange { seat: index + 1, n });
        }
        Ok(index)
    }

    fn hole(cards: &str) -> Result<Hole, PhhError> {
        Ok(Hole::try_from(cards)?)
    }

    fn string(table: &toml::Table, key: TomlKey) -> Result<String, PhhError> {
        table
            .get(key.name())
            .and_then(toml::Value::as_str)
            .map(str::to_string)
            .ok_or(PhhError::Field {
                key,
                expected: TomlShape::String,
            })
    }

    fn array(table: &toml::Table, key: TomlKey) -> Result<&Vec<toml::Value>, PhhError> {
        table
            .get(key.name())
            .and_then(toml::Value::as_array)
            .ok_or(PhhError::Field {
                key,
                expected: TomlShape::Array,
            })
    }

    fn strings(table: &toml::Table, key: TomlKey) -> Result<Vec<String>, PhhError> {
        Parse::array(table, key)?
            .iter()
            .map(|v| {
                v.as_str().map(str::to_string).ok_or(PhhError::Element {
                    key,
                    expected: TomlShape::String,
                })
            })
            .collect()
    }

    /// Settled stacks, doubled. PHH writes a half chip as a float (`10112.5`) when
    /// an odd pot splits two ways, so integers and floats both have to land here.
    fn halves(table: &toml::Table, key: TomlKey) -> Result<Vec<Halves>, PhhError> {
        Parse::array(table, key)?
            .iter()
            .map(|v| {
                v.as_integer()
                    .map(|i| i * 2)
                    .or_else(|| v.as_float().map(|f| Parse::whole(f * 2.0)))
                    .ok_or(PhhError::Element {
                        key,
                        expected: TomlShape::Numeric,
                    })
            })
            .collect()
    }

    fn amounts(table: &toml::Table, key: TomlKey) -> Result<Vec<Amount>, PhhError> {
        Parse::array(table, key)?
            .iter()
            .map(|v| {
                v.as_integer()
                    .map(|i| i as Amount)
                    .or_else(|| v.as_float().map(|f| f as Amount))
                    .ok_or(PhhError::Element {
                        key,
                        expected: TomlShape::Numeric,
                    })
            })
            .collect()
    }

    /// A chip count written as a float, rounded to the nearest integer.
    fn whole(f: f64) -> i64 {
        f.round() as i64
    }
}
