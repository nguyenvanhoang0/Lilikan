//! Cây nơi chốn trong ảnh chụp của bên gọi.
use super::*;
use crate::{common::id::ChapterId, contracts::wiki::v1::*};
use rusqlite::Transaction;
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct PlaceLink {
    pub profile_id: Uuid,
    pub relation_id: Uuid,
    pub certain: bool,
}
#[derive(Debug, PartialEq, Eq)]
pub struct PlaceNode {
    pub profile_id: Uuid,
    pub title: String,
    pub parent_id: Option<Uuid>,
    pub depth: usize,
    pub relation_id: Option<Uuid>,
    pub certain: bool,
    pub other_parents: Vec<PlaceLink>,
    pub adjacent: Vec<PlaceLink>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Occupant {
    pub profile_id: Uuid,
    pub title: String,
    pub at_place_id: Uuid,
    pub relation_id: Uuid,
    pub certain: bool,
}
pub fn place_tree<'a>(
    tx: &Transaction<'a>,
    wiki: &impl WikiProvider<Transaction<'a>>,
    context: Uuid,
    at: Option<ChapterId>,
) -> Result<Vec<PlaceNode>, AppError> {
    Ok(vec![])
}
pub fn place_path<'a>(
    tx: &Transaction<'a>,
    wiki: &impl WikiProvider<Transaction<'a>>,
    context: Uuid,
    profile_id: Uuid,
    at: Option<ChapterId>,
) -> Result<Vec<PlaceLink>, AppError> {
    Ok(vec![])
}
pub fn occupants<'a>(
    tx: &Transaction<'a>,
    wiki: &impl WikiProvider<Transaction<'a>>,
    context: Uuid,
    place_id: Uuid,
    at: Option<ChapterId>,
) -> Result<Vec<Occupant>, AppError> {
    Ok(vec![])
}
