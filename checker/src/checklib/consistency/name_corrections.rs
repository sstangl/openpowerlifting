//! Checks meet data consistency with `lifter-data/name-corrections.dat`.

use std::io::prelude::*;

use crate::{AllMeetData, EntryMap, LifterData, Report};

/// Helper function to look for common whitespace errors.
///
/// TODO: This appears a few times in the codebase: it should be stored in a common place.
fn has_whitespace_errors(s: &str) -> bool {
    s.contains("  ") || s.starts_with(' ') || s.ends_with(' ')
}

/// Checks meet data consistency with `lifter-data/name-corrections.dat`.
pub fn check_name_corrections(
    entrymap: &EntryMap,
    meetdata: &AllMeetData,
    lifterdata: &LifterData,
    reports: &mut Vec<Report>,
) {
    let mut report = Report::new("[lifter-data/name-corrections.dat]".into());

    let filepath = lifterdata.base_path().join("name-corrections.dat");

    let file = match std::fs::File::open(filepath) {
        Ok(file) => file,
        Err(err) => {
            report.error(err);
            return;
        }
    };

    let buf_reader = std::io::BufReader::new(file);

    // Remembers encountered names, in order to detect duplicates.
    let mut nameset = rustc_hash::FxHashSet::<String>::default();

    for (lineres, lineno) in buf_reader.lines().zip(1_u32..) {
        let line = match lineres {
            Ok(line) => line,
            Err(err) => {
                let msg = format!("error reading line {lineno}: {err}");
                report.error(&msg);
                continue;
            }
        };

        // Get the correct name, which is the first comma-separated value.
        let Some((correct_name, rest)) = line.split_once(',') else {
            let msg = format!("Line {lineno}: no comma found, line looks malformed");
            report.error(&msg);
            continue;
        };
        if has_whitespace_errors(correct_name) {
            let msg = format!("Line {lineno}: whitespace error in '{correct_name}'");
            report.error(&msg);
        }

        // That correct name should appear as-is in the database, even with auto-disabiguation.
        let correct_username = match opltypes::Username::from_name(correct_name) {
            Ok(username) => username,
            Err(err) => {
                let msg =
                    format!("Line {lineno}: could not make username from '{correct_name}': {err}");
                report.error(&msg);
                continue;
            }
        };
        let Some(entries) = entrymap.get(&correct_username) else {
            let msg =
                format!("Line {lineno}: Lifter '{correct_name}' does not appear in meet-data");
            report.warning(&msg);
            continue;
        };
        // The name is already enforced to have consistent spelling across all entries by the name consistency pass.
        if let Some(ei) = entries.iter().next() {
            let meetdata_name = &meetdata.entry(*ei).name;
            if meetdata_name != correct_name {
                let msg = format!(
                    "Line {lineno}: Lifter '{correct_name}' appears as '{meetdata_name}' in meet-data",
                );
                report.warning(&msg);
            }
        }

        if nameset.contains(correct_name) {
            let msg =
                format!("Line {lineno}: Name '{correct_name}' appears multiple times in the file");
            report.error(&msg);
        }
        nameset.insert(correct_name.to_string());

        for typo_name in rest.split(',') {
            if has_whitespace_errors(typo_name) {
                let msg = format!("Line {lineno}: whitespace error in '{typo_name}'");
                report.error(&msg);
            }
            let typo_username = match opltypes::Username::from_name(typo_name) {
                Ok(username) => username,
                Err(err) => {
                    let msg =
                        format!("Line {lineno}: could not make username from '{typo_name}': {err}");
                    report.error(&msg);
                    continue;
                }
            };

            // TODO: This is somewhat duplicated with the code above, except equal instead of unequal.
            if let Some(entries) = entrymap.get(&typo_username) {
                if let Some(ei) = entries.iter().next() {
                    let meetdata_name = &meetdata.entry(*ei).name;
                    if meetdata_name == typo_name {
                        let msg = format!(
                            "Line {lineno}: Run `scripts/standardize-names` to apply name corrections",
                        );
                        report.warning(&msg);
                    }
                }
            }

            if nameset.contains(typo_name) {
                let msg =
                    format!("Line {lineno}: Name '{typo_name}' appears multiple times in the file");
                report.error(&msg);
            }
            nameset.insert(typo_name.to_string());
        }

        // TODO: Check that disambiguation numbers that appear are explicit
    }

    if report.has_messages() {
        reports.push(report);
    }
}
