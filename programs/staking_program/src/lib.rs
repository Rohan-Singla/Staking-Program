use anchor_lang::prelude::*;

declare_id!("43w8nQrntYqhc7Unz4LzkEJWHvFqH6nkVmMHxGGL8VvY");

#[program]
pub mod staking_program {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
