use anchor_lang::prelude::*;

declare_id!("WpphrNeTYyRw6NjH5sdjmPd9e1F2jCHLTTsGuyMVsc3");

#[program]
pub mod sample {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
