use anchor_lang::prelude::*;

declare_id!("CJDbi8ZJpQb4UPGrsXs1yB6mE7htcMAnkPCkdnX2kQZj");

#[program]
pub mod calci {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.calci_acc.result = 0;
        ctx.accounts.calci_acc.payer = ctx.accounts.fee_payer.key();

        msg!("Greetings from calculator program : {:?}", ctx.program_id);
        msg!("Greetings from payer : {:?}", ctx.accounts.fee_payer);
        Ok(())
    }

    pub fn add(ctx: Context<Add>, a: u64, b: u64) -> Result<()> {
        ctx.accounts.calci_acc.result = a.checked_add(b).unwrap();
        msg!("Addition of two numbers");
        Ok(())
    }

    pub fn sub(ctx: Context<Sub>, a: u64, b: u64) -> Result<()> {
        ctx.accounts.calci_acc.result = ((a as i64 - b as i64).abs()) as u64;
        msg!("Substraction of two numbers");
        Ok(())
    }

    pub fn div(ctx: Context<Div>, a: u64, b: u64) -> Result<()> {
        require!(b != 0, ErrorCode::DivisionByZero);
        ctx.accounts.calci_acc.result = a / b;
        msg!("Division of two numbers");
        Ok(())
    }

}

#[account]
#[derive(InitSpace)]
pub struct CalciResults {
    result: u64,    // 8 bytes
    payer: Pubkey,  // 32 bytes
    payer1: Pubkey, // 32 bytes
    payer2: Pubkey, // 32 bytes
    val: u16,       // 2 bytes
    num: u8,        // 1 bytes
}

#[error_code]
pub enum ErrorCode {
    #[msg("Division by zero not possible")]
    DivisionByZero,
}

// here we wantt to create e account to store
// the result of addition and the payer's public key
// who is calling the add function.
// and initialize the value
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    fee_payer: Signer<'info>,
    // CalciResults :: INIT_SPACE  auto calculates the space
    //  discriminator has to be addeed manually ( 8 )
    #[account(init,space = 8 + CalciResults :: INIT_SPACE,payer = fee_payer,seeds=[b"calci",fee_payer.key().as_ref()],bump)]
    calci_acc: Account<'info, CalciResults>,

    system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Add<'info> {
    #[account(mut)] // only mut cause we are interacting with already created account
    calci_acc: Account<'info, CalciResults>,
}

#[derive(Accounts)]
pub struct Sub<'info> {
    #[account(mut)] // only mut cause we are interacting with already created account
    calci_acc: Account<'info, CalciResults>,
}

#[derive(Accounts)]
pub struct Div<'info> {
    #[account(mut)] // only mut cause we are interacting with already created account
    calci_acc: Account<'info, CalciResults>,
}
