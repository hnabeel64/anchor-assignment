use anchor_lang::prelude::*;

declare_id!("4KAwZuzNQt5BnFNZQVv7tMht1h66GMNwhdqYBDk8GKnV");

#[program]
pub mod voting_system {
    use super::*;

    /// Creates a new keypair-based Poll account, stores the creator and question,
    /// initializes vote counts to zero, and starts the poll as open.
    pub fn create_poll(ctx: Context<CreatePoll>, question: String) -> Result<()> {
        require!(question.len() <= Poll::MAX_QUESTION_LENGTH, VotingError::QuestionTooLong);

        let poll = &mut ctx.accounts.poll;
        poll.creator = ctx.accounts.creator.key();
        poll.question = question;
        poll.yes_votes = 0;
        poll.no_votes = 0;
        poll.is_closed = false;

        Ok(())
    }

    /// Casts a vote on an open poll. True increments yes_votes and false increments no_votes,
    /// with checked arithmetic to prevent overflow.
    pub fn vote(ctx: Context<Vote>, choice: bool) -> Result<()> {
        let poll = &mut ctx.accounts.poll;
        require!(!poll.is_closed, VotingError::PollClosed);

        if choice {
            poll.yes_votes = poll.yes_votes.checked_add(1).ok_or(VotingError::Overflow)?;
        } else {
            poll.no_votes = poll.no_votes.checked_add(1).ok_or(VotingError::Overflow)?;
        }

        Ok(())
    }

    /// Closes the poll so no more votes can be cast. Only the original creator can close it.
    pub fn close_poll(ctx: Context<ClosePoll>) -> Result<()> {
        ctx.accounts.poll.is_closed = true;
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(question: String)]
pub struct CreatePoll<'info> {
    #[account(init, payer = creator, space = Poll::SPACE)]
    pub poll: Account<'info, Poll>,

    #[account(mut)]
    pub creator: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Vote<'info> {
    #[account(mut)]
    pub poll: Account<'info, Poll>,
}

#[derive(Accounts)]
pub struct ClosePoll<'info> {
    #[account(mut, has_one = creator @ VotingError::Unauthorized)]
    pub poll: Account<'info, Poll>,

    pub creator: Signer<'info>,
}

#[account]
pub struct Poll {
    pub creator: Pubkey,
    pub question: String,
    pub yes_votes: u64,
    pub no_votes: u64,
    pub is_closed: bool,
}

impl Poll {
    pub const MAX_QUESTION_LENGTH: usize = 200;
    pub const SPACE: usize = 8 + 32 + 4 + Self::MAX_QUESTION_LENGTH + 8 + 8 + 1;
}

#[error_code]
pub enum VotingError {
    #[msg("The poll is already closed.")]
    PollClosed,
    #[msg("Only the poll creator can close this poll.")]
    Unauthorized,
    #[msg("Vote count overflowed.")]
    Overflow,
    #[msg("Question is too long.")]
    QuestionTooLong,
}
