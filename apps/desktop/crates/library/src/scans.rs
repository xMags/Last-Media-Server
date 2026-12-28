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

/// What a scan is doing: `Scanning`, and below it `48 of 132 files`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanState {
    pub doing: &'static str,
    pub so_far: Option<String>,
}

/// The same in the row of its library, where the name is already said.
pub fn scan_state(scan: &Scan) -> ScanState {
    match scan {
        Scan::Waiting(_) => ScanState {
            doing: "Waiting",
            so_far: None,
        },
        Scan::Running(progress) => {
            let doing = match progress.phase {
                ScanPhase::Files => "Scanning",
                ScanPhase::Metadata => "Fetching details",
            };
            ScanState {
                doing,
                so_far: Some(so_far(progress)),
            }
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
            (Scan::Waiting(ScanWaiting::Queued), "Waiting", None),
            (
                scan(ScanPhase::Files, 1300, None),
                "Scanning",
                Some("1,300 files"),
            ),
            (
                scan(ScanPhase::Files, 48, Some(132)),
                "Scanning",
                Some("48 of 132 files"),
            ),
            (
                scan(ScanPhase::Metadata, 4, Some(9)),
                "Fetching details",
                Some("4 of 9"),
            ),
        ];
        for (scan, doing, so_far) in cases {
            let so_far = so_far.map(str::to_owned);
            assert_eq!(scan_state(&scan), ScanState { doing, so_far });
        }
    }
}
