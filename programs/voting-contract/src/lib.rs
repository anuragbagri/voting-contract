use anchor_lang::prelude::*;

declare_id!("DP9D4DUR5UyQtqGemjw7Le7hQkmyZwwdTTgnbcrT5oeK");

#[program]
pub mod voting_contract {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
