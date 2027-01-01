//! The service: finds phones through systemd-resolved, calls the paired
//! ones, and answers Settings. It only ever calls out, which phones wait
//! for, so this computer needs no open port, and nobody learns of it but a
//! phone that its person picked.

pub mod book;
pub mod bus;
mod call;
pub mod code;
pub mod control;
pub mod desk;
mod error;
pub mod file;
pub mod found;
pub mod identity;
pub mod link;
pub mod packet;
mod resolved;
pub mod status;
pub mod teller;
mod tls;
mod trust;
pub mod update;

pub use error::Error;
