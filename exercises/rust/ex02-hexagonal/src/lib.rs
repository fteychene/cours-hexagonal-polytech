//! La billetterie en architecture hexagonale.
//!
//! `domain` ne dépend d'aucune crate d'infrastructure (ni axum, ni rusqlite).
//! Vérifiez : `grep -r "axum\|rusqlite" src/domain` ne renvoie rien.
pub mod adapters;
pub mod domain;
