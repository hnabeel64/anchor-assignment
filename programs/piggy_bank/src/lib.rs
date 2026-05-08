use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("5iv3XMUfRcKEFcm8o9NuXf1J62r3m2Gvitmd62Dn2Ann");

#[program]
pub mod piggy_bank {
    use super::*;

    /// Creates a new PDA-based PiggyBank account for the owner and stores its nickname,
    /// goal amount, total deposited counter, and withdrawal counter.
    pub fn create_bank(ctx: Context<CreateBank>, nickname: String, goal_amount: u64) -> Result<()> {
        require!(nickname.len() <= PiggyBank::MAX_NICKNAME_LENGTH, PiggyBankError::NicknameTooLong);

        let bank = &mut ctx.accounts.piggy_bank;
        bank.owner = ctx.accounts.owner.key();
        bank.nickname = nickname;
        bank.goal_amount = goal_amount;
        bank.total_deposited = 0;
        bank.withdrawal_count = 0;

        Ok(())
    }

    /// Deposits lamports from the owner signer into the PiggyBank PDA using a System Program CPI,
    /// then safely increments total_deposited.
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        require!(amount > 0, PiggyBankError::ZeroAmount);
        require!(amount <= PiggyBank::MAX_DEPOSIT_AMOUNT, PiggyBankError::AmountTooLarge);

        let cpi_accounts = Transfer {
            from: ctx.accounts.owner.to_account_info(),
            to: ctx.accounts.piggy_bank.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(ctx.accounts.system_program.to_account_info(), cpi_accounts);
        transfer(cpi_ctx, amount)?;

        let bank = &mut ctx.accounts.piggy_bank;
        bank.total_deposited = bank
            .total_deposited
            .checked_add(amount)
            .ok_or(PiggyBankError::Overflow)?;

        Ok(())
    }

    /// Withdraws lamports from the PiggyBank PDA back to the owner. The account is program-owned,
    /// so this example directly adjusts lamports while keeping the PDA rent-exempt.
    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        require!(amount > 0, PiggyBankError::ZeroAmount);

        let rent = Rent::get()?;
        let min_balance = rent.minimum_balance(PiggyBank::SPACE);
        let bank_info = ctx.accounts.piggy_bank.to_account_info();
        let owner_info = ctx.accounts.owner.to_account_info();

        let available = bank_info
            .lamports()
            .checked_sub(min_balance)
            .ok_or(PiggyBankError::InsufficientFunds)?;

        require!(available >= amount, PiggyBankError::InsufficientFunds);

        **bank_info.try_borrow_mut_lamports()? = bank_info
            .lamports()
            .checked_sub(amount)
            .ok_or(PiggyBankError::InsufficientFunds)?;

        **owner_info.try_borrow_mut_lamports()? = owner_info
            .lamports()
            .checked_add(amount)
            .ok_or(PiggyBankError::Overflow)?;

        let bank = &mut ctx.accounts.piggy_bank;
        bank.withdrawal_count = bank
            .withdrawal_count
            .checked_add(1)
            .ok_or(PiggyBankError::Overflow)?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateBank<'info> {
    #[account(
        init,
        payer = owner,
        space = PiggyBank::SPACE,
        seeds = [b"piggy_bank", owner.key().as_ref()],
        bump
    )]
    pub piggy_bank: Account<'info, PiggyBank>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(
        mut,
        seeds = [b"piggy_bank", owner.key().as_ref()],
        bump,
        has_one = owner @ PiggyBankError::Unauthorized
    )]
    pub piggy_bank: Account<'info, PiggyBank>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"piggy_bank", owner.key().as_ref()],
        bump,
        has_one = owner @ PiggyBankError::Unauthorized
    )]
    pub piggy_bank: Account<'info, PiggyBank>,

    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
pub struct PiggyBank {
    pub owner: Pubkey,
    pub nickname: String,
    pub goal_amount: u64,
    pub total_deposited: u64,
    pub withdrawal_count: u32,
}

impl PiggyBank {
    pub const MAX_NICKNAME_LENGTH: usize = 32;
    pub const MAX_DEPOSIT_AMOUNT: u64 = 10_000_000_000;
    pub const SPACE: usize = 8 + 32 + 4 + Self::MAX_NICKNAME_LENGTH + 8 + 8 + 4;
}

#[error_code]
pub enum PiggyBankError {
    #[msg("The nickname is too long.")]
    NicknameTooLong,
    #[msg("Amount must be greater than zero.")]
    ZeroAmount,
    #[msg("Amount cannot be greater than 10 SOL.")]
    AmountTooLarge,
    #[msg("Only the owner can perform this action.")]
    Unauthorized,
    #[msg("The piggy bank does not have enough withdrawable lamports.")]
    InsufficientFunds,
    #[msg("Arithmetic overflow occurred.")]
    Overflow,
}
