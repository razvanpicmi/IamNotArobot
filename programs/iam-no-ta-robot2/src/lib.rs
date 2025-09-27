use anchor_lang::prelude::*;
use solana_program::sysvar::clock::Clock;

declare_id!("GgUpFS5Vav1rfwXMRReHrjt1L3HaFyqkMourntJFYNiF");

#[program]
pub mod identity_mining {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let state = &mut ctx.accounts.state;
        state.last_identity_time = Clock::get()?.unix_timestamp;
        state.identity_count = 0;
        Ok(())
    }

    pub fn mine_identity(ctx: Context<MineIdentity>, bidder: Pubkey) -> Result<()> {
        let state = &mut ctx.accounts.state;
        let clock = Clock::get()?;

        // Verificăm dacă a trecut o oră
        require!(
            clock.unix_timestamp >= state.last_identity_time + 3600,
            IdentityError::NotTimeYet
        );

        // Actualizăm timestamp-ul și contorul de identități
        state.last_identity_time = clock.unix_timestamp;
        state.identity_count += 1;

        // Generăm identitatea nouă
        let new_identity = Identity {
            id: state.identity_count,
            owner: bidder,
            creation_time: clock.unix_timestamp,
            score: 1,
        };

        // Salvăm identitatea în contul de program
        let identity_account = &mut ctx.accounts.identity_account;
        identity_account.set_inner(new_identity);

        msg!("Identitate minată pentru: {:?}", bidder);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = user, space = 8 + 8 + 8)]
    pub state: Account<'info, State>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct MineIdentity<'info> {
    #[account(mut)]
    pub state: Account<'info, State>,
    #[account(init, payer = user, space = 8 + 32 + 8 + 8 + 8)]
    pub identity_account: Account<'info, Identity>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct State {
    pub last_identity_time: i64,
    pub identity_count: u64,
}

#[account]
pub struct Identity {
    pub id: u64,
    pub owner: Pubkey,
    pub creation_time: i64,
    pub score: u64,
}

#[error_code]
pub enum IdentityError {
    #[msg("Nu a trecut încă o oră de la ultima identitate creată.")]
    NotTimeYet,
}
