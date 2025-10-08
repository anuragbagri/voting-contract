use anchor_lang::prelude::*;

const ANCHOR_DESCIMINATOR_SIZE: u32 = 8;
declare_id!("DP9D4DUR5UyQtqGemjw7Le7hQkmyZwwdTTgnbcrT5oeK");

#[program]
pub mod voting_contract {

    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count = 0;

        let registration = &mut ctx.accounts.registration;
        registration.count = 0;
        Ok(())
    }

    pub fn create_poll(
        ctx: Context<CreatePoll>,
        description: String,
        start: u64,
        end: u64,
    ) -> Result<()> {
        if start >= end {
            return Err(ErrorCode::InvalidDates.into());
        }
        let counter = &mut ctx.accounts.counter;
        counter.count += 1;

        let poll = &mut ctx.accounts.poll;
        poll.id = counter.count;
        poll.description = description;
        poll.start = start;
        poll.end = end;
        poll.candidates = 0;
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init,
        payer = user,
        space = ANCHOR_DESCIMINATOR_SIZE + 8,
        seeds = [b"counter"],
        bump
    )]
    pub counter: Account<'info, Counter>,

    #[account(
        init,
        payer = user,
        space = ANCHOR_DESCIMINATOR_SIZE + 8,
        seeds = [b"registration"],
        bump
    )]
    pub registration: Account<'info, Registration>,

    pub system_program: Program<'info, System>,
}

#[account]
pub struct Counter {
    pub count: u64,
}

#[account]
pub struct Registration {
    pub count: u64,
}

#[derive(Accounts)]
pub struct CreatePoll<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[accounts(
        init,
        payer = user,
        space = ANCHOR_DESCIMINATOR_SIZE + Poll::INIT_SPACE,
        seeds = [(counter.count + 1).to_le_bytes().as_ref()],
        bump
    )]
    pub poll: Account<'info, Poll>,

    #[account(
        mut,
        seeds = [b"counter"],
        bump
    )]
    pub counter: Account<'info, Counter>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Poll {
    pub id: u64,
    #[max_len(200)]
    pub description: String,
    pub start: u64,
    pub end: u64,
    pub candidates: u64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("start date cannot be greater then end date")]
    InvalidDates,
}
