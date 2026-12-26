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
        let text = std::fs::read_to_string(path).map_err(|source| PhhError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        Parse::parse(&text, &path.display().to_string()).map_err(|source| PhhError::Load {
            path: path.to_path_buf(),
            source: Box::new(source),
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
        let read = |source| PhhError::Read {
            path: dir.to_path_buf(),
            source,
        };
        for entry in std::fs::read_dir(dir).map_err(read)? {
            let path = entry.map_err(read)?.path();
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
        let variant = Parse::string(&table, "variant").ok_or(PhhError::Variant)?;
        let starting_stacks = Parse::amounts(&table, "starting_stacks").ok_or(PhhError::Stacks)?;
        let n = starting_stacks.len();
        let actions = table
            .get("actions")
            .and_then(toml::Value::as_array)
            .ok_or(PhhError::Actions)?
            .iter()
            .map(|v| v.as_str().ok_or(PhhError::Actions))
            .collect::<Result<Vec<_>, PhhError>>()?
            .into_iter()
            .map(|s| Parse::step(s, n))
            .collect::<Result<Vec<_>, PhhError>>()?;
        Ok(Record::new(
            variant,
            Parse::amounts(&table, "antes").unwrap_or_else(|| vec![0; n]),
            Parse::amounts(&table, "blinds_or_straddles").unwrap_or_else(|| vec![0; n]),
            table.get("min_bet").and_then(toml::Value::as_integer).unwrap_or(0) as Amount,
            starting_stacks,
            Parse::halves(&table, "finishing_stacks").unwrap_or_default(),
            Parse::strings(&table, "players").unwrap_or_default(),
            actions,
            table
                .get("hand")
                .and_then(toml::Value::as_integer)
                .map(i64::cast_unsigned),
            source.to_string(),
        ))
    }

    /// Parses one action string. `n` bounds the seat index. A bare `sm` is a
    /// muck: the player forfeits without revealing.
    fn step(s: &str, n: usize) -> Result<Step, PhhError> {
        let f = s.split_whitespace().collect::<Vec<_>>();
        match f.as_slice() {
            ["d", "dh", who, cards] => Ok(Step::Deal(Parse::seat(who, n)?, Parse::hole(cards)?)),
            ["d", "db", cards] => Ok(Step::Board(Card::parse(cards).map_err(|_| PhhError::Cards)?)),
            [who, "f"] => Ok(Step::Fold(Parse::seat(who, n)?)),
            [who, "cc"] => Ok(Step::CheckCall(Parse::seat(who, n)?)),
            [who, "cbr", amount] => Ok(Step::BetTo(Parse::seat(who, n)?, amount.parse::<Amount>()?)),
            [who, "sm", cards] => Ok(Step::Show(Parse::seat(who, n)?, Parse::hole(cards)?)),
            [who, "sm"] => Ok(Step::Muck(Parse::seat(who, n)?)),
            _ => Err(PhhError::Action),
        }
    }

    /// `p3` → seat index 2. PHH seats are 1-indexed.
    pub(super) fn seat(who: &str, n: usize) -> Result<usize, PhhError> {
        let index = who
            .strip_prefix('p')
            .ok_or(PhhError::Seat)?
            .parse::<usize>()?
            .checked_sub(1)
            .ok_or(PhhError::Seat)?;
        if index >= n {
            return Err(PhhError::Range { seat: index + 1, n });
        }
        Ok(index)
    }

    fn hole(cards: &str) -> Result<Hole, PhhError> {
        Hole::try_from(cards).map_err(|_| PhhError::Cards)
    }

    fn string(table: &toml::Table, key: &str) -> Option<String> {
        table.get(key).and_then(toml::Value::as_str).map(str::to_string)
    }

    fn strings(table: &toml::Table, key: &str) -> Option<Vec<String>> {
        table
            .get(key)
            .and_then(toml::Value::as_array)?
            .iter()
            .map(|v| v.as_str().map(str::to_string))
            .collect()
    }

    /// Settled stacks, doubled. PHH writes a half chip as a float (`10112.5`) when
    /// an odd pot splits two ways, so integers and floats both have to land here.
    fn halves(table: &toml::Table, key: &str) -> Option<Vec<Halves>> {
        table
            .get(key)
            .and_then(toml::Value::as_array)?
            .iter()
            .map(|v| {
                v.as_integer()
                    .map(|i| i * 2)
                    .or_else(|| v.as_float().map(|f| (f * 2.0).round() as i64))
            })
            .collect()
    }

    fn amounts(table: &toml::Table, key: &str) -> Option<Vec<Amount>> {
        table
            .get(key)
            .and_then(toml::Value::as_array)?
            .iter()
            .map(|v| {
                v.as_integer()
                    .map(|i| i as Amount)
                    .or_else(|| v.as_float().map(|f| f as Amount))
            })
            .collect()
    }
}
