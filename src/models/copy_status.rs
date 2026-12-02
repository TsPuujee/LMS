use laravel::prelude::*;
use serde::{Deserialize, Serialize};

/// The state of one physical copy of a book.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CopyStatus {
    Available,
    Borrowed,
    Lost,
    Damaged,
    Withdrawn,
}

/// A `{ value, label }` pair for a dropdown.
#[derive(Clone, Debug, Serialize)]
pub struct StatusOption {
    pub value: CopyStatus,
    pub label: &'static str,
}

impl CopyStatus {
    pub const ALL: [CopyStatus; 5] = [
        CopyStatus::Available,
        CopyStatus::Borrowed,
        CopyStatus::Lost,
        CopyStatus::Damaged,
        CopyStatus::Withdrawn,
    ];

    /// Statuses a librarian may set by hand. "Borrowed" is only ever set by
    /// the loan workflow so it always matches an open loan.
    pub const MANUAL: [CopyStatus; 4] = [
        CopyStatus::Available,
        CopyStatus::Lost,
        CopyStatus::Damaged,
        CopyStatus::Withdrawn,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CopyStatus::Available => "Байгаа",
            CopyStatus::Borrowed => "Зээлсэн",
            CopyStatus::Lost => "Алдагдсан",
            CopyStatus::Damaged => "Гэмтсэн",
            CopyStatus::Withdrawn => "Хасагдсан",
        }
    }

    pub fn is_manual(self) -> bool {
        self != CopyStatus::Borrowed
    }

    pub fn options(manual_only: bool) -> Vec<StatusOption> {
        let statuses: &[CopyStatus] = if manual_only { &Self::MANUAL } else { &Self::ALL };

        statuses
            .iter()
            .map(|&value| StatusOption {
                value,
                label: value.label(),
            })
            .collect()
    }
}
