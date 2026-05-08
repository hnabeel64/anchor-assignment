use anchor_lang::prelude::*;

declare_id!("9xkzqcCR9GGbLVSrZbtywxcne2SMNQfpwEaGHL91627W");

#[program]
pub mod message_board {
    use super::*;

    /// Creates a new keypair-based Message account with the connected signer as author,
    /// stores the content and timestamp, and starts edit_count at zero.
    pub fn post_message(ctx: Context<PostMessage>, content: String, timestamp: i64) -> Result<()> {
        require!(content.len() <= Message::MAX_CONTENT_LENGTH, MessageBoardError::ContentTooLong);

        let message = &mut ctx.accounts.message;
        message.author = ctx.accounts.author.key();
        message.content = content;
        message.timestamp = timestamp;
        message.edit_count = 0;

        Ok(())
    }

    /// Edits an existing message. Only the original author can edit, and a message can be edited
    /// no more than five times.
    pub fn edit_message(ctx: Context<EditMessage>, new_content: String) -> Result<()> {
        require!(new_content.len() <= Message::MAX_CONTENT_LENGTH, MessageBoardError::ContentTooLong);

        let message = &mut ctx.accounts.message;
        require!(message.edit_count < Message::MAX_EDITS, MessageBoardError::MaxEditsReached);

        message.content = new_content;
        message.edit_count = message
            .edit_count
            .checked_add(1)
            .ok_or(MessageBoardError::Overflow)?;

        Ok(())
    }

    /// Deletes the message account and returns its rent lamports to the author.
    /// Anchor performs the actual account close after this instruction succeeds.
    pub fn delete_message(_ctx: Context<DeleteMessage>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct PostMessage<'info> {
    #[account(init, payer = author, space = Message::SPACE)]
    pub message: Account<'info, Message>,

    #[account(mut)]
    pub author: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct EditMessage<'info> {
    #[account(mut, has_one = author @ MessageBoardError::NotAuthor)]
    pub message: Account<'info, Message>,

    pub author: Signer<'info>,
}

#[derive(Accounts)]
pub struct DeleteMessage<'info> {
    #[account(mut, has_one = author @ MessageBoardError::NotAuthor, close = author)]
    pub message: Account<'info, Message>,

    #[account(mut)]
    pub author: Signer<'info>,
}

#[account]
pub struct Message {
    pub author: Pubkey,
    pub content: String,
    pub timestamp: i64,
    pub edit_count: u8,
}

impl Message {
    pub const MAX_CONTENT_LENGTH: usize = 280;
    pub const MAX_EDITS: u8 = 5;
    pub const SPACE: usize = 8 + 32 + 4 + Self::MAX_CONTENT_LENGTH + 8 + 1;
}

#[error_code]
pub enum MessageBoardError {
    #[msg("Only the original author can perform this action.")]
    NotAuthor,
    #[msg("This message has already reached the maximum number of edits.")]
    MaxEditsReached,
    #[msg("The message content is too long.")]
    ContentTooLong,
    #[msg("Edit count overflowed.")]
    Overflow,
}
