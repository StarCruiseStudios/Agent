//! The contract every engine for items passes. Each case runs for every
//! namespace in [`fixture::ENGINE_NAMESPACES`] and uses only the public
//! interface, so an engine joins the suite by adding its namespaces there.

mod atomicity;
mod fixture;
mod history;
mod identity;
mod positions;
mod relations;
