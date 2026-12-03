//! The Store's backend, with no knowledge of Tauri.

pub mod model;
pub mod service;
pub mod view;

pub use model::Model;
pub use service::{Notify, Store};
pub use view::{
    Action, ActionView, AppPage, BlockView, Card, CategoryLink, DetailRow, Empty, Find, FindKind,
    FindRow, Header, InstalledRow, LinkView, Message, Nav, NavCategory, NewsItem, Page,
    RatingsView, ReleaseView, ReviewView, Section, Snapshot, Status, View,
};
