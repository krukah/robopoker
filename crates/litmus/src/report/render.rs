//! Markdown report rendering. Mirrors the Python runner's output so
//! both produce comparable reports.

use crate::{CategoryDef, Scenarios};
use crate::{Outcome, Status};
use kicker::{ApiGridUsage, ApiStatus};
use std::collections::BTreeMap;
use std::fmt::Write;

/// Namespace for the render routines.
pub struct Render;

impl Render {
    pub fn render(
        api_label: &str,
        status: Option<&ApiStatus>,
        scenarios: &Scenarios,
        outcomes: &[Outcome],
        grid_usage: Option<&[ApiGridUsage]>,
    ) -> String {
        Render::write(api_label, status, scenarios, outcomes, grid_usage).expect("writing to a String cannot fail")
    }

    fn write(
        api_label: &str,
        status: Option<&ApiStatus>,
        scenarios: &Scenarios,
        outcomes: &[Outcome],
        grid_usage: Option<&[ApiGridUsage]>,
    ) -> Result<String, std::fmt::Error> {
        let mut out = String::new();
        let ts = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S");
        writeln!(out, "# Blueprint litmus — {ts}Z\n")?;
        writeln!(out, "**API**: `{api_label}`\n")?;
        if let Some(s) = status {
            let exp = s.exploit().map_or_else(|| "n/a".to_string(), |v| format!("{v:.1}"));
            writeln!(out, "**Blueprint**: epoch={}  infosets={}  sum_regret={exp}\n", s.epoch(), s.infosets())?;
        }

        let mut pass = 0usize;
        let mut fail = 0usize;
        let mut skip = 0usize;
        let mut error = 0usize;
        for o in outcomes {
            match o.status() {
                Status::Pass => pass += 1,
                Status::Fail => fail += 1,
                Status::Skip => skip += 1,
                Status::Error => error += 1,
            }
        }
        out.push_str("## Summary\n\n");
        writeln!(out, "- **PASS**: {pass}")?;
        writeln!(out, "- **FAIL**: {fail}")?;
        writeln!(out, "- **SKIP**: {skip}")?;
        if error > 0 {
            writeln!(out, "- **ERROR**: {error}")?;
        }
        writeln!(out, "- **Total**: {}\n", outcomes.len())?;

        // Group by category
        let mut by_cat: BTreeMap<&str, Vec<&Outcome>> = BTreeMap::new();
        for o in outcomes {
            by_cat.entry(o.case().category()).or_default().push(o);
        }

        for (cat, items) in &by_cat {
            writeln!(out, "## Category: `{cat}`\n")?;
            if let Some(meta) = scenarios.categories().get(*cat) {
                Render::render_category_intro(meta, &mut out)?;
            }
            out.push_str("| Case | Kind | Edge | Status | Detail |\n");
            out.push_str("|---|---|---|---|---|\n");
            for o in items {
                let kind = format!("{:?}", o.case().kind()).to_lowercase();
                writeln!(
                    out,
                    "| {} | `{}` | `{}` | **{}** | {} |",
                    o.case().name(),
                    kind,
                    Render::edge_label(o.case().edge()),
                    o.status().label(),
                    Render::escape_pipes(o.detail()),
                )?;
            }
            out.push('\n');

            for o in items {
                if !matches!(o.status(), Status::Pass) {
                    Render::render_failure_block(o, &mut out)?;
                }
            }
        }

        if let Some(rows) = grid_usage {
            Render::render_grid_usage(rows, &mut out)?;
            Render::render_grid_census(rows, &mut out)?;
        }

        out.push_str("## Methodology\n\n");
        out.push_str(
            "See [`scripts/litmus/README.md`](../scripts/litmus/README.md) and \
             [`bin/litmus/scenarios.json`](../bin/litmus/scenarios.json). The \
             compositional schema uses named hands/histories/categories; tests \
             reference them rather than inlining. Families auto-expand a template \
             across a matrix.\n\n",
        );
        Ok(out)
    }

    fn render_category_intro(meta: &CategoryDef, out: &mut String) -> std::fmt::Result {
        writeln!(out, "_{}_\n", meta.description())
    }

    fn render_failure_block(o: &Outcome, out: &mut String) -> std::fmt::Result {
        writeln!(out, "### {}\n", o.case().name())?;
        if let Some(desired) = o.case().desired() {
            writeln!(out, "**Desired**: {desired}\n")?;
        }
        if matches!(o.status(), Status::Fail | Status::Error)
            && let Some(diag) = o.case().diagnosis_if_violated()
        {
            writeln!(out, "**Diagnosis**: {diag}\n")?;
        }
        if let Some(historical) = o.case().historical()
            && let Some(ctx) = historical.context()
        {
            writeln!(out, "**Historical**: {ctx}\n")?;
        }
        Ok(())
    }

    fn render_grid_usage(rows: &[ApiGridUsage], out: &mut String) -> std::fmt::Result {
        out.push_str("## Aggregate `!` (shove) frequency by street\n\n");
        out.push_str(
            "Two views: `avg_freq` overweights low-visit decisions; \
             `weighted_freq` approximates real-game shove rate.\n\n",
        );
        out.push_str("| street | n_decisions | n_dominant | % dominant | avg_freq | weighted_freq |\n");
        out.push_str("| --- | --- | --- | --- | --- | --- |\n");
        for street in ["preflop", "flop", "turn", "river"] {
            for r in rows {
                if r.street() == street && r.edge() == "!" {
                    let n_dec = r.n_decisions_with_edge();
                    let n_dom = r.n_dominant();
                    let dom_pct = if n_dec > 0 { Render::percent(n_dom, n_dec) } else { 0.0 };
                    writeln!(
                        out,
                        "| {} | {} | {} | {:.1}% | {:.1}% | {:.2}% |",
                        street,
                        n_dec,
                        n_dom,
                        dom_pct,
                        r.avg_freq() * 100.0,
                        r.weighted_freq() * 100.0,
                    )?;
                    break;
                }
            }
        }
        out.push('\n');
        Ok(())
    }

    fn render_grid_census(rows: &[ApiGridUsage], out: &mut String) -> std::fmt::Result {
        out.push_str("## Grid usage by street\n\n");
        out.push_str("Every edge, among the decisions that offer it.\n\n");
        out.push_str("| street | edge | n_decisions | avg_freq | weighted_freq |\n");
        out.push_str("| --- | --- | --- | --- | --- |\n");
        ["preflop", "flop", "turn", "river"]
            .iter()
            .flat_map(|street| rows.iter().filter(move |r| r.street() == *street))
            .try_for_each(|r| {
                writeln!(
                    out,
                    "| {} | `{}` | {} | {:.1}% | {:.2}% |",
                    r.street(),
                    r.edge(),
                    r.n_decisions_with_edge(),
                    r.avg_freq() * 100.0,
                    r.weighted_freq() * 100.0,
                )
            })?;
        out.push('\n');
        Ok(())
    }

    /// `part` of `whole`, in percent.
    #[allow(clippy::cast_precision_loss, reason = "decision counts stay far below 2^52")]
    fn percent(part: i64, whole: i64) -> f64 {
        part as f64 / whole as f64 * 100.0
    }

    fn escape_pipes(s: &str) -> String {
        s.replace('|', "\\|")
    }

    /// Human-readable name for an edge glyph.
    fn edge_label(glyph: &str) -> String {
        match glyph {
            "?" => "deal".to_string(),
            "F" => "fold".to_string(),
            "*" => "call".to_string(),
            "O" => "check".to_string(),
            "!" => "jam".to_string(),
            size => size.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Regression: `O` is `Edge::Check`. Printing it bare reads as "open",
    /// which inverts how every `flop_cbet` / `flop_air` assertion scans.
    #[test]
    fn check_glyph_does_not_read_as_open() {
        assert_eq!(Render::edge_label("O"), "check");
        assert_eq!(Render::edge_label("!"), "jam");
        assert_eq!(Render::edge_label("F"), "fold");
    }

    /// Sizes are self-describing and must survive verbatim.
    #[test]
    fn sizes_pass_through() {
        assert_eq!(Render::edge_label("2bb"), "2bb");
        assert_eq!(Render::edge_label("1:2"), "1:2");
    }

    /// The labels must agree with the parser they claim to describe.
    #[test]
    fn labels_agree_with_parse_edge() {
        use kicker::Edge;
        assert_eq!(crate::Catalog::parse_edge("O").unwrap(), Edge::Check);
        assert_eq!(crate::Catalog::parse_edge("!").unwrap(), Edge::Shove);
        assert_eq!(crate::Catalog::parse_edge("F").unwrap(), Edge::Fold);
    }
}
