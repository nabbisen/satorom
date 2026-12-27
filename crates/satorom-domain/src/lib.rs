//! The domain kernel of satorom.
//!
//! This crate holds the rules of the platform and nothing else: it performs no
//! input or output, and it knows neither the database nor the web.
//!
//! The model rests on one distinction, which every module here follows:
//!
//! * a **place** is a lasting thing in the world ([`place`]);
//! * an **observation** is an event: somebody stated something about a place
//!   on some date, by some method ([`observation`]);
//! * a **condition** is an interpretation: what the observations of one
//!   attribute of one place say when they are read together ([`condition`]).
//!
//! Observations are never overwritten and never averaged into a score. What
//! can be said about a place is defined by a versioned [`vocabulary`], where
//! every statement comes from is kept as [`provenance`], and what the public
//! may see is produced by an explicit step, [`publication`], and read through
//! the [`catalog`].

pub mod area;
pub mod catalog;
pub mod condition;
pub mod geo;
pub mod id;
pub mod ingest;
pub mod observation;
pub mod place;
pub mod provenance;
pub mod publication;
pub mod text;
pub mod value;
pub mod vocabulary;

#[cfg(test)]
mod testing;
