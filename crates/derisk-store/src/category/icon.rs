//! The sections' icons.

use super::Category;

impl Category {
    /// The icon of section `name`, a name in derisk's icon set. No two sections
    /// of a category share one, nor does one have its category's. Papirus draws
    /// all of these in one colour.
    #[must_use]
    pub fn section_icon(name: &str) -> &'static str {
        match name {
            "Building" => "builder",
            "Debugger" => "debug-step-into",
            "IDE" => "format-text-code",
            "GUIDesigner" => "interface",
            "Profiling" => "speedometer",
            "RevisionControl" => "rabbitvcs-branch",
            "Translation" | "Languages" => "lucide-languages",
            "WebDevelopment" | "WebBrowser" => "globe",
            "Calendar" => "office-calendar",
            "ContactManagement" => "x-office-address-book",
            "Database" => "drive-multidisk",
            "Chart" => "office-chart-bar",
            "Finance" | "Economy" => "taxes-finances",
            "FlowChart" => "view-list-tree",
            "PDA" => "lucide-notebook-tabs",
            "ProjectManagement" => "view-time-schedule",
            "Presentation" => "x-office-presentation",
            "Spreadsheet" => "x-office-spreadsheet",
            "WordProcessor" => "x-office-document",
            "Publishing" => "document-print",
            "Dictionary" => "accessories-dictionary",
            "Email" => "mail-unread",
            "2DGraphics" => "shapes",
            "VectorGraphics" => "draw-bezier-curves",
            "RasterGraphics" => "draw-brush",
            "3DGraphics" => "draw-cuboid",
            "Scanning" => "scanner",
            "OCR" => "edit-select-text",
            "Photography" => "camera-photo",
            "Viewer" => "view-reveal",
            "Dialup" => "modem",
            "InstantMessaging" => "view-conversation-balloon",
            "Chat" => "dialog-messages",
            "IRCClient" => "feather-hash",
            "Feed" => "application-rss+xml",
            "FileTransfer" => "lucide-arrow-right-left",
            "HamRadio" | "Tuner" => "internet-radio",
            "News" => "view-pim-news",
            "P2P" => "preferences-desktop-sharing",
            "RemoteAccess" => "preferences-desktop-remote-desktop",
            "Telephony" => "call-start",
            "VideoConference" => "camera-web",
            _ => Self::played(name),
        }
    }

    /// The icons of what is heard, watched and played.
    fn played(name: &str) -> &'static str {
        match name {
            "Midi" => "input-keyboard",
            "Mixer" => "multimedia-equalizer",
            "Sequencer" => "kdenlive-show-audiothumb",
            "TV" => "tv",
            "AudioVideoEditing" => "edit-cut",
            "Player" => "media-playback-start",
            "Recorder" => "audio-input-microphone",
            "DiscBurning" => "media-optical",
            "Music" => "audio-x-generic",
            "ActionGame" => "edit-bomb",
            "AdventureGame" => "compass",
            "ArcadeGame" => "input-gaming",
            "BoardGame" => "games-config-board",
            "BlocksGame" => "code-block",
            "CardGame" => "edit-duplicate",
            "KidsGame" => "face-smile-big",
            "LogicGame" => "extension",
            "RolePlaying" | "Security" => "security-high",
            "Shooter" => "crosshairs",
            "Simulation" => "emoji-travel",
            "SportsGame" | "Sports" => "emoji-activities",
            "StrategyGame" => "flag",
            "Amusement" => "emoji-symbols",
            "Emulator" => "computer",
            _ => Self::studied(name),
        }
    }

    /// The icons of what is learnt and looked into.
    fn studied(name: &str) -> &'static str {
        match name {
            "Art" => "preferences-color",
            "Construction" => "applications-engineering",
            "History" => "hourglass",
            "Humanities" => "system-users",
            "Literature" => "library",
            "Spirituality" => "daytime-sunrise",
            "Geography" => "map-globe",
            "ArtificialIntelligence" => "lucide-bot",
            "Astronomy" => "night-light",
            "Biology" => "emoji-nature",
            "Chemistry" => "distribute-graph-directed",
            "ComputerScience" | "Core" => "cpu",
            "DataVisualization" => "office-chart-line",
            "Electricity" => "sensors-voltage",
            "Geology" => "dialog-layers",
            "Geoscience" => "atmosphere",
            "ImageProcessing" => "image-adjust",
            "Maps" => "mark-location",
            "Math" => "applications-education-mathematics",
            "NumericalAnalysis" => "labplot-xy-equation-curve",
            "MedicalSoftware" => "emblem-favorite",
            "Physics" => "kstars_solarsystem",
            "Robotics" => "automated-tasks",
            "ParallelComputing" => "network-server",
            "Electronics" => "memory",
            "Engineering" => "lucide-wrench",
            _ => Self::of_the_system(name),
        }
    }

    /// The icons of what looks after the computer and its files.
    fn of_the_system(name: &str) -> &'static str {
        match name {
            "FileManager" => "system-file-manager",
            "TerminalEmulator" => "utilities-terminal",
            "Filesystem" => "drive-harddisk",
            "Monitor" => "utilities-system-monitor",
            "PackageManager" => "package-x-generic",
            "Archiving" => "archive",
            "Compression" => "file-roller",
            "FileTools" => "emblem-documents",
            "Accessibility" => "preferences-desktop-accessibility",
            "Calculator" => "accessories-calculator",
            "Clock" => "preferences-system-time",
            "TextEditor" => "accessories-text-editor",
            "TextTools" => "tool-text",
            "Documentation" => "help-contents",
            _ => "applications-other",
        }
    }
}
