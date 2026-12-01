//! The conformance suites of the adapters of `wb` (#3), and the runner that holds an adapter to them.
//!
//! The suites are written against interface 1.0, in `docs/adapters.md` of fa1k3n/watchbill, and
//! nothing else. An adapter is read with the rules of `wb`'s loader, each operation is run as a
//! list of words against the recorded answers of its tool, `result` is run with `jq`, and a
//! failure is mapped by `errors`. The runner starts no program but `jq`, and reaches no network.

pub mod adapter;
pub mod command;
pub mod interface;
pub mod recording;
pub mod run;
pub mod suite;
pub mod yamlfile;
