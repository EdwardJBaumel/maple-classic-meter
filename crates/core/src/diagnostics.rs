use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorSeverity {
    Info,
    Warn,
    Error,
}

impl ErrorSeverity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorSubsystem {
    Capture,
    Ocr,
    Pricer,
    Database,
    Hotkeys,
    PopBrowser,
}

impl ErrorSubsystem {
    pub fn label(self) -> &'static str {
        match self {
            Self::Capture => "Capture",
            Self::Ocr => "OCR",
            Self::Pricer => "AutoPricer",
            Self::Database => "SQLite",
            Self::Hotkeys => "Hotkeys",
            Self::PopBrowser => "PopBrowser",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorCodeSpec {
    pub code: &'static str,
    pub severity: ErrorSeverity,
    pub subsystem: ErrorSubsystem,
    pub title: &'static str,
    pub remediation: &'static str,
}

pub const ERROR_CODE_CATALOG: &[ErrorCodeSpec] = &[
    ErrorCodeSpec {
        code: "MCM-CAP-101",
        severity: ErrorSeverity::Warn,
        subsystem: ErrorSubsystem::Capture,
        title: "MapleStory window not attached",
        remediation: "Launch MapleStory Classic World; MCM attaches to MapleStoryClass.",
    },
    ErrorCodeSpec {
        code: "MCM-CAP-102",
        severity: ErrorSeverity::Warn,
        subsystem: ErrorSubsystem::Capture,
        title: "Game window minimized or zero-sized",
        remediation: "Restore the MapleStory window to Windowed or Borderless Fullscreen.",
    },
    ErrorCodeSpec {
        code: "MCM-CAP-103",
        severity: ErrorSeverity::Error,
        subsystem: ErrorSubsystem::Capture,
        title: "All-black capture frame (exclusive fullscreen)",
        remediation: "Press Alt+Enter in MapleStory to switch to Windowed or Borderless mode.",
    },
    ErrorCodeSpec {
        code: "MCM-CAP-104",
        severity: ErrorSeverity::Error,
        subsystem: ErrorSubsystem::Capture,
        title: "Full-frame snapshot unavailable",
        remediation: "Ensure MapleStory is visible on screen (not minimized) and retry Scan.",
    },
    ErrorCodeSpec {
        code: "MCM-OCR-201",
        severity: ErrorSeverity::Error,
        subsystem: ErrorSubsystem::Ocr,
        title: "Windows Media OCR engine unavailable",
        remediation: "Install the English (en-US) OCR pack under Windows Language Settings.",
    },
    ErrorCodeSpec {
        code: "MCM-OCR-202",
        severity: ErrorSeverity::Warn,
        subsystem: ErrorSubsystem::Ocr,
        title: "Bottom status strip reading rejected",
        remediation: "Keep the bottom LV / HP / MP / EXP bar uncovered by chat or cursor.",
    },
    ErrorCodeSpec {
        code: "MCM-OCR-203",
        severity: ErrorSeverity::Info,
        subsystem: ErrorSubsystem::Ocr,
        title: "Single-frame EXP spike held for confirmation",
        remediation: "Automatic 2-frame spike guard blocked a transient OCR digit misread.",
    },
    ErrorCodeSpec {
        code: "MCM-OCR-204",
        severity: ErrorSeverity::Warn,
        subsystem: ErrorSubsystem::Ocr,
        title: "Minimap title did not match Classic catalog",
        remediation: "Expand the top-left minimap (M) or set manual map override in Session.",
    },
    ErrorCodeSpec {
        code: "MCM-OCR-205",
        severity: ErrorSeverity::Warn,
        subsystem: ErrorSubsystem::Ocr,
        title: "On-demand UI window scan matched zero entries",
        remediation: "Open Quest Log (Q), Key Config (\\), or Inventory (I) clearly before Scan.",
    },
    ErrorCodeSpec {
        code: "MCM-PRC-301",
        severity: ErrorSeverity::Warn,
        subsystem: ErrorSubsystem::Pricer,
        title: "No hovered item tooltip detected on screen",
        remediation: "Hover over an item in Inventory (I) or FM so its tooltip box shows first.",
    },
    ErrorCodeSpec {
        code: "MCM-PRC-302",
        severity: ErrorSeverity::Info,
        subsystem: ErrorSubsystem::Pricer,
        title: "Unlisted item title read via raw OCR",
        remediation: "Verify item spelling in Auto-Pricer before jumping to MesoWatch.",
    },
    ErrorCodeSpec {
        code: "MCM-PRC-303",
        severity: ErrorSeverity::Warn,
        subsystem: ErrorSubsystem::Pricer,
        title: "Market Watch scan found no watched items with prices",
        remediation: "Open an FM shop listing watched items or paste listing text manually.",
    },
    ErrorCodeSpec {
        code: "MCM-DB-401",
        severity: ErrorSeverity::Error,
        subsystem: ErrorSubsystem::Database,
        title: "Disk SQLite sessions.db open failed (in-memory fallback)",
        remediation: "Verify write permissions on %APPDATA%\\MapleClassicMeter\\sessions.db.",
    },
    ErrorCodeSpec {
        code: "MCM-DB-402",
        severity: ErrorSeverity::Error,
        subsystem: ErrorSubsystem::Database,
        title: "SQLite persistence write failed",
        remediation: "Check available disk space and ensure sessions.db is not read-only.",
    },
    ErrorCodeSpec {
        code: "MCM-DB-403",
        severity: ErrorSeverity::Info,
        subsystem: ErrorSubsystem::Database,
        title: "Active character profile switched",
        remediation: "Class, Potions, Quests, Safe Sell, and Keybinds swapped to active IGN.",
    },
    ErrorCodeSpec {
        code: "MCM-HK-501",
        severity: ErrorSeverity::Warn,
        subsystem: ErrorSubsystem::Hotkeys,
        title: "Global shortcut registration conflict",
        remediation: "Another app claimed a Ctrl+Shift hotkey; use HUD buttons or close it.",
    },
    ErrorCodeSpec {
        code: "MCM-HK-502",
        severity: ErrorSeverity::Error,
        subsystem: ErrorSubsystem::Hotkeys,
        title: "Click-through cursor state change failed",
        remediation: "Press Ctrl+Shift+L again or click Lock on the HUD header.",
    },
    ErrorCodeSpec {
        code: "MCM-WEB-601",
        severity: ErrorSeverity::Error,
        subsystem: ErrorSubsystem::PopBrowser,
        title: "Invalid Pop-Browser URL",
        remediation: "Enter a valid https:// URL (e.g. https://meso.watch).",
    },
    ErrorCodeSpec {
        code: "MCM-WEB-602",
        severity: ErrorSeverity::Error,
        subsystem: ErrorSubsystem::PopBrowser,
        title: "Pop-Browser WebView2 window failed to open",
        remediation: "Ensure Microsoft Edge WebView2 Runtime is installed and unlocked.",
    },
];

pub fn lookup_error_spec(code: &str) -> Option<&'static ErrorCodeSpec> {
    ERROR_CODE_CATALOG.iter().find(|s| s.code == code)
}

pub fn error_catalog() -> Vec<ErrorCodeSpec> {
    ERROR_CODE_CATALOG.to_vec()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticLogEntry {
    pub seq: u64,
    pub timestamp_ms: u64,
    pub code: String,
    pub severity: ErrorSeverity,
    pub subsystem: ErrorSubsystem,
    pub title: String,
    pub detail: String,
    pub remediation: String,
    pub occurrences: u32,
}

impl DiagnosticLogEntry {
    pub fn format_line(&self) -> String {
        let ts = self.timestamp_ms;
        let sev = self.severity.label();
        let code = &self.code;
        let sub = self.subsystem.label();
        let title = &self.title;
        let detail = &self.detail;
        let fix = &self.remediation;
        let sfx = if self.occurrences > 1 {
            format!(" (x{})", self.occurrences)
        } else {
            String::new()
        };
        format!("[{ts}] [{sev}] [{code}] ({sub}) {title}{sfx} - {detail} | Fix: {fix}")
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticLogger {
    entries: VecDeque<DiagnosticLogEntry>,
    max_entries: usize,
    next_seq: u64,
}

impl Default for DiagnosticLogger {
    fn default() -> Self {
        Self::new(250)
    }
}

impl DiagnosticLogger {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: VecDeque::with_capacity(max_entries.max(16)),
            max_entries: max_entries.max(16),
            next_seq: 1,
        }
    }

    /// Records an event by `MCM-*` code, deduplicating consecutive identical `(code, detail)`
    /// events by incrementing `occurrences` and returning `Some(formatted_line)` only when a new
    /// distinct entry is appended (prevents disk log spam).
    pub fn record(
        &mut self,
        code: &str,
        detail: impl Into<String>,
        timestamp_ms: u64,
    ) -> Option<String> {
        let detail_str = detail.into();
        if let Some(last) = self.entries.back_mut() {
            if last.code == code && last.detail == detail_str {
                last.occurrences = last.occurrences.saturating_add(1);
                last.timestamp_ms = timestamp_ms;
                return None;
            }
        }

        let (severity, subsystem, title, remediation) = match lookup_error_spec(code) {
            Some(spec) => (spec.severity, spec.subsystem, spec.title, spec.remediation),
            None => (
                ErrorSeverity::Info,
                ErrorSubsystem::Capture,
                "Unclassified event",
                "Inspect diagnostic detail.",
            ),
        };

        let entry = DiagnosticLogEntry {
            seq: self.next_seq,
            timestamp_ms,
            code: code.to_string(),
            severity,
            subsystem,
            title: title.to_string(),
            detail: detail_str,
            remediation: remediation.to_string(),
            occurrences: 1,
        };
        self.next_seq = self.next_seq.saturating_add(1);
        let line = entry.format_line();
        if self.entries.len() >= self.max_entries {
            self.entries.pop_front();
        }
        self.entries.push_back(entry);
        Some(line)
    }

    pub fn entries_newest_first(&self) -> Vec<DiagnosticLogEntry> {
        self.entries.iter().rev().cloned().collect()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduplicates_repeated_codes_and_resolves_catalog_metadata() {
        let mut logger = DiagnosticLogger::new(32);
        let first = logger.record("MCM-CAP-101", "Searching for MapleStoryClass", 1_000);
        assert!(first.is_some());
        let dup = logger.record("MCM-CAP-101", "Searching for MapleStoryClass", 2_000);
        assert!(dup.is_none());

        logger.record("MCM-PRC-301", "Tooltip frame not found", 3_000);
        let list = logger.entries_newest_first();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].code, "MCM-PRC-301");
        assert_eq!(list[1].code, "MCM-CAP-101");
        assert_eq!(list[1].occurrences, 2);
        assert_eq!(list[1].severity, ErrorSeverity::Warn);
        assert!(error_catalog().len() >= 18);
    }
}
