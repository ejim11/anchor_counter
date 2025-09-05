//Introduce the pre-import module of the anchor framework
use anchor_lang::prelude::*;
use std::ops::DerefMut;

//The on-chain address of the program
declare_id!("3Vg9yrVTKRjKL9QaBWsZq4w7UsePHAttuZDbrZK3G5pf");

//Instruction processing logic
#[program]
mod anchor_counter {
    use super::*;

    // Initialize the account with the provided instruction_data as the initial value of the counter
    pub fn initialize(ctx: Context<InitializeAccounts>) -> Result<()> {
        let counter = ctx.accounts.counter.deref_mut();
        let bump = ctx.bumps.counter;

        // how can we access the authority here. Here, we set this field to the public key of the passed-in authority account., explain this
        *counter = Counter {
            authority: *ctx.accounts.authority.key,
            count: 0,
            bump,
        };

        Ok(())
    }

    // Increment the counter by 1 based on the initial value
    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        require_keys_eq!(
            ctx.accounts.counter.authority,
            ctx.accounts.authority.key(),
            CustomError::Unauthorized
        );

        // let counter = &mut ctx.accounts.counter;
        // msg!("Previous counter: {}", counter.count);
        // counter.count = counter.count.checked_add(1).unwrap();
        ctx.accounts.counter.count += 1;
        msg!("Counter incremented. Current count: {}", ctx.accounts.counter.count);
        Ok(())
    }
}

//The set of accounts involved in the instruction
#[derive(Accounts)]
pub struct InitializeAccounts<'info> {
    #[account(
        init,
        seeds = [b"my_seed", authority.key().as_ref()],
        bump,
        payer = authority,
        space = 8 + 8
    )]
    pub counter: Account<'info, Counter>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Increment<'info> {
    #[account(
        mut,
        seeds = [b"my_seed", authority.key().as_ref()],
        bump
    )]
    pub counter: Account<'info, Counter>,
    pub authority: Signer<'info>,
}

// Custom account type
#[account]
pub struct Counter {
    authority: Pubkey,
    count: u64,
    bump: u8,
}

impl Counter {
    // size of the account type identifier + size of Pubkey + size of u64 + size of u8
    pub const SIZE: usize = 8 + 32 + 8 + 1;
}

#[error_code]
pub enum CustomError {
    #[msg("You are not authorized to perform this action.")]
    Unauthorized,
}
