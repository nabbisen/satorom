//! The public web interface of satorom.
//!
//! The site is plain HTML made on the server. Every page works without
//! scripts, cookies or images, in Japanese, in Easy Japanese and in English,
//! and reads nothing but the published places of a
//! [`Catalog`](satorom_domain::catalog::Catalog).
//!
//! [`router`] makes the site from a [`Site`]. What listens on the network is
//! left to the program that uses it.

mod app;
mod assets;
mod clock;
mod guard;
mod locale;
mod messages;
mod query;
mod route;
mod ruby;
mod terms;
mod view;

#[cfg(test)]
mod audit;
#[cfg(test)]
mod logged;

pub use app::{Mode, Site, router};
pub use clock::Clock;
pub use locale::Locale;
pub use messages::MessagesError;
