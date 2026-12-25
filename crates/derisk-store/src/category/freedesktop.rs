//! The freedesktop menu categories, and which of the store's each is.

use super::Category;

impl Category {
    /// The main category a freedesktop category name is, if it is one.
    #[must_use]
    pub fn main(name: &str) -> Option<Self> {
        Some(match name {
            "AudioVideo" | "Audio" | "Video" => Self::AudioVideo,
            "Development" => Self::Development,
            "Education" => Self::Education,
            "Game" => Self::Games,
            "Graphics" => Self::Graphics,
            "Network" => Self::Internet,
            "Office" => Self::Productivity,
            "Science" => Self::Science,
            "System" | "Settings" => Self::System,
            "Utility" => Self::Utilities,
            _ => return None,
        })
    }

    /// The main categories an additional category belongs under, from the
    /// menu specification's table of additional categories ("Related
    /// Categories"), with `Utility` dropped where a narrower one is listed.
    #[must_use]
    pub fn related(name: &str) -> &'static [Self] {
        use Category::{
            AudioVideo, Development, Education, Games, Graphics, Internet, Productivity, Science,
            System, Utilities,
        };
        match name {
            "Building" | "Debugger" | "IDE" | "GUIDesigner" | "Profiling" | "RevisionControl"
            | "Translation" | "WebDevelopment" => &[Development],
            "Calendar" | "ContactManagement" | "Database" | "Chart" | "Finance" | "FlowChart"
            | "PDA" | "ProjectManagement" | "Presentation" | "Spreadsheet" | "WordProcessor"
            | "Publishing" => &[Productivity],
            "Dictionary" => &[Productivity, Education],
            "Email" => &[Productivity, Internet],
            "2DGraphics" | "VectorGraphics" | "RasterGraphics" | "3DGraphics" | "Scanning"
            | "OCR" | "Photography" => &[Graphics],
            "Viewer" => &[Graphics, Productivity],
            "Dialup" | "InstantMessaging" | "Chat" | "IRCClient" | "Feed" | "FileTransfer"
            | "HamRadio" | "News" | "P2P" | "RemoteAccess" | "Telephony" | "VideoConference"
            | "WebBrowser" => &[Internet],
            "Midi" | "Mixer" | "Sequencer" | "Tuner" | "TV" | "AudioVideoEditing" | "Player"
            | "Recorder" | "DiscBurning" | "Music" => &[AudioVideo],
            "ActionGame" | "AdventureGame" | "ArcadeGame" | "BoardGame" | "BlocksGame"
            | "CardGame" | "KidsGame" | "LogicGame" | "RolePlaying" | "Shooter" | "Simulation"
            | "SportsGame" | "StrategyGame" | "Amusement" => &[Games],
            "Emulator" => &[Games, System],
            "Art" | "Construction" | "Languages" | "History" | "Humanities" | "Literature"
            | "Spirituality" | "Sports" | "Geography" => &[Education],
            "ArtificialIntelligence"
            | "Astronomy"
            | "Biology"
            | "Chemistry"
            | "ComputerScience"
            | "DataVisualization"
            | "Economy"
            | "Electricity"
            | "Geology"
            | "Geoscience"
            | "ImageProcessing"
            | "Maps"
            | "Math"
            | "NumericalAnalysis"
            | "MedicalSoftware"
            | "Physics"
            | "Robotics"
            | "ParallelComputing"
            | "Electronics"
            | "Engineering" => &[Science],
            "FileManager" | "TerminalEmulator" | "Filesystem" | "Monitor" | "Security"
            | "PackageManager" | "Core" => &[System],
            "Archiving" | "Compression" | "FileTools" | "Accessibility" | "Calculator"
            | "Clock" | "TextEditor" | "TextTools" | "Documentation" => &[Utilities],
            _ => &[],
        }
    }
}
