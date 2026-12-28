//! How far looking through a library is, in words.

use crate::words::count;
use lms_api::{LibraryDetails, Scan, ScanPhase, ScanProgress};

/// `Scanning Films, 48 of 132 files`, for the first library that is being scanned.
pub fn scan_line<'a>(libraries: impl IntoIterator<Item = &'a LibraryDetails>) -> Option<String> {
    libraries
        .into_iter()
        .find_map(|library| match &library.scan {
            Some(Scan::Running(progress)) => {
                let doing = match progress.phase {
                    ScanPhase::Files => "Scanning",
                    ScanPhase::Metadata => "Fetching details for",
                };
                Some(format!("{doing} {}, {}", library.name, so_far(progress)))
            }
            _ => None,
        })
}

/// The same in the row of its library, where the name is already said.
pub fn scan_state(scan: &Scan) -> String {
    match scan {
        Scan::Waiting(_) => "Waiting".into(),
        Scan::Running(progress) => {
            let doing = match progress.phase {
                ScanPhase::Files => "Scanning",
                ScanPhase::Metadata => "Fetching details",
            };
            format!("{doing}, {}", so_far(progress))
        }
    }
}

fn so_far(progress: &ScanProgress) -> String {
    let unit = match progress.phase {
        ScanPhase::Files => " files",
        ScanPhase::Metadata => "",
    };
    let done = count(progress.done);
    match progress.total {
        Some(total) => format!("{done} of {}{unit}", count(total)),
        None => format!("{done}{unit}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lms_api::ScanWaiting;

    #[test]
    fn says_how_far_a_scan_is() {
        let scan = |phase, done, total| Scan::Running(ScanProgress { phase, done, total });
        let cases = [
            (Scan::Waiting(ScanWaiting::Queued), "Waiting"),
            (scan(ScanPhase::Files, 1300, None), "Scanning, 1,300 files"),
            (
                scan(ScanPhase::Files, 48, Some(132)),
                "Scanning, 48 of 132 files",
            ),
            (
                scan(ScanPhase::Metadata, 4, Some(9)),
                "Fetching details, 4 of 9",
            ),
        ];
        for (scan, words) in cases {
            assert_eq!(scan_state(&scan), words);
        }
    }
}
