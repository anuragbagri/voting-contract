use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Poll {
    pub id: u64,
    #[max_len(280)]
    pub description: u64,
    pub start: u64,
    pub end: u64,
    pub candidates: u64,
}
