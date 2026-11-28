//! Checks for consistency with respect to `lifter-data/social-*` data files.

use crate::{EntryMap, LifterData, Report};

/// Checks social media links for consistency for all lifters.
///
/// Every lifter with a social should appear in the data,
/// and there should be unambiguous interaction with disambiguations.
///
/// TODO: This can be combined with the privacy scan, since it's very similar.
pub fn check_socials_all(entrymap: &EntryMap, lifterdata: &LifterData, reports: &mut Vec<Report>) {
    let mut report = Report::new("[Socials Consistency]".into());

    for (username, data) in lifterdata.iter_usernames() {
        // Filter to usernames with social media attached.
        if data.instagram.is_none() {
            continue;
        };

        // Every lifter with social media marked should exist in the data.
        if !entrymap.contains_key(username) {
            let msg = format!("social-instagram.csv: Lifter '{username}' not found in meet-data");
            report.error(msg);
        }

        // If a lifter with social media is not disambiguated, there should be no variants.
        // Otherwise, automatic disambiguation may lift results out of privacy.
        if !username.has_variant() {
            let variants = entrymap.get_variants_of(username);
            if !variants.is_empty() {
                let msg = format!(
                    "social-instagram.csv: Lifter '{username}' needs specifying variant ({} found)",
                    variants.len()
                );
                report.error(msg);
            }
        }
    }

    if report.has_messages() {
        reports.push(report);
    }
}
