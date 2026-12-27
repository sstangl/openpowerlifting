//! CSV data export for the Lifter page.

use opldb::{self, Entry, Lifter, Meet};
use opltypes::*;

use std::error;

pub fn make_export_row<'a>(
    lifter: &'a Lifter,
    entry: &'a Entry,
    meet: &'a Meet,
) -> opltypes::ExportRow<'a> {
    // Convert from Option<String> to Option<&'a str> while hardcoding &'static "".
    let division: &str = if let Some(div) = &entry.division {
        div.as_str()
    } else {
        ""
    };

    ExportRow {
        name: &lifter.name,
        sex: entry.sex,
        event: entry.event,
        equipment: entry.equipment,
        age: entry.age,
        ageclass: entry.ageclass,
        birthyearclass: entry.birthyearclass,
        division,
        bodyweightkg: entry.bodyweightkg,
        weightclasskg: entry.weightclasskg,
        squat1kg: entry.squat1kg.into(),
        squat2kg: entry.squat2kg.into(),
        squat3kg: entry.squat3kg.into(),
        squat4kg: entry.squat4kg.into(),
        best3squatkg: entry.best3squatkg.into(),
        bench1kg: entry.bench1kg.into(),
        bench2kg: entry.bench2kg.into(),
        bench3kg: entry.bench3kg.into(),
        bench4kg: entry.bench4kg.into(),
        best3benchkg: entry.best3benchkg.into(),
        deadlift1kg: entry.deadlift1kg.into(),
        deadlift2kg: entry.deadlift2kg.into(),
        deadlift3kg: entry.deadlift3kg.into(),
        deadlift4kg: entry.deadlift4kg.into(),
        best3deadliftkg: entry.best3deadliftkg.into(),
        totalkg: entry.totalkg,
        place: entry.place,
        dots: entry.dots,
        wilks: entry.wilks,
        glossbrenner: entry.glossbrenner,
        goodlift: entry.goodlift,
        tested: if entry.tested { "Yes" } else { "" },
        country: entry.lifter_country,
        state: entry
            .lifter_state
            .map(opltypes::states::State::to_state_string),
        federation: meet.federation,
        parent_federation: meet.federation.sanctioning_body(meet.date),
        date: meet.date,
        meet_country: meet.country,
        meet_state: meet.state.as_ref().map(|s| s.to_string()),
        meet_town: meet.town.as_deref(),
        meet_name: &meet.name,
        sanctioned: if meet.sanctioned { "Yes" } else { "No" },
    }
}

/// Export single-lifter data as a CSV file.
pub fn export_csv(
    opldb: &opldb::OplDb,
    lifter_id: u32,
    entry_filter: Option<fn(&opldb::OplDb, &Entry) -> bool>,
) -> Result<String, Box<dyn error::Error>> {
    let lifter = opldb.lifter(lifter_id);
    let mut entries = opldb.entries_for_lifter(lifter_id);

    // Filter and sort the entries, oldest entries first.
    if let Some(f) = entry_filter {
        entries.retain(|e| f(opldb, e))
    }
    entries.sort_unstable_by_key(|e| &opldb.meet(e.meet_id).date);

    // Build the CSV output.
    let mut wtr = csv::Writer::from_writer(vec![]);
    for entry in entries.into_iter().rev() {
        let meet = opldb.meet(entry.meet_id);
        wtr.serialize(make_export_row(lifter, entry, meet))?;
    }

    Ok(String::from_utf8(wtr.into_inner()?)?)
}
