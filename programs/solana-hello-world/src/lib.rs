use anchor_lang::prelude::*;

declare_id!("7CLasgvjVbz4HKecvYYFEsozYqaMZ3wdbswjWXJV3AcV");

#[program]
pub mod solana_hello_world {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
