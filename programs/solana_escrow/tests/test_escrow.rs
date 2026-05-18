#[cfg(test)]
mod tests {
    use {
        anchor_lang::{
            prelude::msg,
            solana_program::{instruction::Instruction, program_pack::Pack},
            system_program::ID as SYSTEM_PROGRAM_ID,
            AccountDeserialize, InstructionData, ToAccountMetas,
        },
        anchor_spl::{
            associated_token::{self, ID as ASSOCIATED_TOKEN_PROGRAM_ID},
            token::spl_token,
        },
        litesvm::LiteSVM,
        litesvm_token::{
            spl_token::ID as TOKEN_PROGRAM_ID, CreateAssociatedTokenAccount, CreateMint, MintTo,
        },
        solana_keypair::Keypair,
        solana_message::Message,
        solana_pubkey::Pubkey,
        solana_signer::Signer,
        solana_transaction::Transaction,
    };

    fn setup() -> (LiteSVM, Keypair) {
        let program_id = solana_escrow::id();
        let payer = Keypair::new();
        let mut svm = LiteSVM::new();
        let bytes = include_bytes!("../../../target/deploy/solana_escrow.so");
        svm.add_program(program_id, bytes).unwrap();
        svm.airdrop(&payer.pubkey(), 1_000_000_000_000).unwrap();
        (svm, payer)
    }

    #[test]
    fn test_make_take() {
        let (mut program, payer) = setup();

        let maker = payer.pubkey();
        let take_payer = Keypair::new();
        let taker = take_payer.pubkey();

        let mint_a = CreateMint::new(&mut program, &payer)
            .decimals(6)
            .authority(&maker)
            .send()
            .unwrap();
        msg!("Mint A: {}\n", mint_a);

        let mint_b = CreateMint::new(&mut program, &payer)
            .decimals(6)
            .authority(&maker)
            .send()
            .unwrap();
        msg!("Mint B: {}\n", mint_b);

        let maker_ata_a = CreateAssociatedTokenAccount::new(&mut program, &payer, &mint_a)
            .owner(&maker)
            .send()
            .unwrap();
        msg!("Maker ATA A: {}\n", maker_ata_a);

        let maker_ata_b = CreateAssociatedTokenAccount::new(&mut program, &payer, &mint_b)
            .owner(&maker)
            .send()
            .unwrap();
        msg!("Maker ATA B: {}\n", maker_ata_b);

        let taker_ata_a = CreateAssociatedTokenAccount::new(&mut program, &payer, &mint_a)
            .owner(&taker)
            .send()
            .unwrap();
        msg!("Taker ATA A: {}\n", taker_ata_a);

        let taker_ata_b = CreateAssociatedTokenAccount::new(&mut program, &payer, &mint_b)
            .owner(&taker)
            .send()
            .unwrap();
        msg!("Taker ATA B: {}\n", taker_ata_b);

        let escrow = Pubkey::find_program_address(
            &[b"escrow", maker.as_ref(), &442u64.to_le_bytes()],
            &solana_escrow::id(),
        )
        .0;
        msg!("Escrow PDA: {}\n", escrow);

        let vault = associated_token::get_associated_token_address(&escrow, &mint_a);
        msg!("Vault PDA: {}\n", vault);

        MintTo::new(&mut program, &payer, &mint_a, &maker_ata_a, 1_000_000_000)
            .send()
            .unwrap();

        MintTo::new(&mut program, &payer, &mint_b, &taker_ata_b, 1_000_000_000)
            .send()
            .unwrap();

        let make_instruction = Instruction {
            program_id: solana_escrow::id(),
            accounts: solana_escrow::accounts::MakeAccounts {
                maker,
                mint_a,
                mint_b,
                maker_ata_a,
                escrow,
                vault,
                associated_token_program: ASSOCIATED_TOKEN_PROGRAM_ID,
                token_program: TOKEN_PROGRAM_ID,
                system_program: SYSTEM_PROGRAM_ID,
            }
            .to_account_metas(None),
            data: solana_escrow::instruction::Make {
                seed: 442u64,
                deposit: 10,
                receive: 10,
            }
            .data(),
        };

        let message = Message::new(&[make_instruction], Some(&payer.pubkey()));
        let recent_blockhash = program.latest_blockhash();
        let transaction = Transaction::new(&[&payer], message, recent_blockhash);
        let tx = program.send_transaction(transaction).unwrap();

        msg!("\n\nMake transaction successful");
        msg!("CUs Consumed: {}", tx.compute_units_consumed);
        msg!("Tx Signature: {}", tx.signature);

        let vault_account = program.get_account(&vault).unwrap();
        let vault_data = spl_token::state::Account::unpack(&vault_account.data).unwrap();
        assert_eq!(vault_data.amount, 10);
        assert_eq!(vault_data.owner, escrow);
        assert_eq!(vault_data.mint, mint_a);

        let escrow_account = program.get_account(&escrow).unwrap();
        let escrow_data =
            solana_escrow::state::Escrow::try_deserialize(&mut escrow_account.data.as_ref())
                .unwrap();
        assert_eq!(escrow_data.seed, 442u64);
        assert_eq!(escrow_data.maker, maker);
        assert_eq!(escrow_data.mint_a, mint_a);
        assert_eq!(escrow_data.mint_b, mint_b);
        assert_eq!(escrow_data.receive, 10);

        msg!("\n\nAll MAKE test pass!");

        let taker_ata_b_account = program.get_account(&taker_ata_b).unwrap();
        let taker_ata_b_data =
            spl_token::state::Account::unpack(&taker_ata_b_account.data).unwrap();
        let old_taker_amount = taker_ata_b_data.amount;

        let take_instruction = Instruction {
            program_id: solana_escrow::id(),
            accounts: solana_escrow::accounts::TakeAccounts {
                taker,
                maker,
                mint_a,
                mint_b,
                taker_ata_a,
                taker_ata_b,
                maker_ata_b,
                escrow,
                vault,
                associated_token_program: ASSOCIATED_TOKEN_PROGRAM_ID,
                token_program: TOKEN_PROGRAM_ID,
                system_program: SYSTEM_PROGRAM_ID,
            }
            .to_account_metas(Some(true)),
            data: solana_escrow::instruction::Take {}.data(),
        };

        let message = Message::new(&[take_instruction], Some(&payer.pubkey()));
        let recent_blockhash = program.latest_blockhash();
        let transaction = Transaction::new(&[&take_payer, &payer], message, recent_blockhash);
        let tx = program.send_transaction(transaction).unwrap();

        msg!("\n\nTake transaction successful");
        msg!("CUs Consumed: {}", tx.compute_units_consumed);
        msg!("Tx Signature: {}", tx.signature);

        let maker_ata_b_account = program.get_account(&maker_ata_b).unwrap();
        let maker_ata_b_data =
            spl_token::state::Account::unpack(&maker_ata_b_account.data).unwrap();
        assert_eq!(maker_ata_b_data.amount, 10);

        let taker_ata_a_account = program.get_account(&taker_ata_a).unwrap();
        let taker_ata_a_data =
            spl_token::state::Account::unpack(&taker_ata_a_account.data).unwrap();
        assert_eq!(taker_ata_a_data.amount, 10);

        let taker_ata_b_account = program.get_account(&taker_ata_b).unwrap();
        let taker_ata_b_data =
            spl_token::state::Account::unpack(&taker_ata_b_account.data).unwrap();
        let new_amount = old_taker_amount - 10;
        assert_eq!(taker_ata_b_data.amount, new_amount);

        let vault_account = program.get_account(&vault);
        assert!(vault_account.is_none(), "Vault is closed");
    }

    #[test]
    fn test_make_refund() {
        let (mut program, payer) = setup();
        let maker = payer.pubkey();
        let take_payer = Keypair::new();
        let taker = take_payer.pubkey();

        let mint_a = CreateMint::new(&mut program, &payer)
            .decimals(6)
            .authority(&maker)
            .send()
            .unwrap();
        let mint_b = CreateMint::new(&mut program, &payer)
            .decimals(6)
            .authority(&maker)
            .send()
            .unwrap();

        let maker_ata_a = CreateAssociatedTokenAccount::new(&mut program, &payer, &mint_a)
            .owner(&maker)
            .send()
            .unwrap();
        let _maker_ata_b = CreateAssociatedTokenAccount::new(&mut program, &payer, &mint_b)
            .owner(&maker)
            .send()
            .unwrap();
        let _taker_ata_a = CreateAssociatedTokenAccount::new(&mut program, &payer, &mint_a)
            .owner(&taker)
            .send()
            .unwrap();
        let taker_ata_b = CreateAssociatedTokenAccount::new(&mut program, &payer, &mint_b)
            .owner(&taker)
            .send()
            .unwrap();

        let escrow = Pubkey::find_program_address(
            &[b"escrow", maker.as_ref(), &442u64.to_le_bytes()],
            &solana_escrow::id(),
        )
        .0;
        let vault = associated_token::get_associated_token_address(&escrow, &mint_a);

        MintTo::new(&mut program, &payer, &mint_a, &maker_ata_a, 1_000_000_000)
            .send()
            .unwrap();
        MintTo::new(&mut program, &payer, &mint_b, &taker_ata_b, 1_000_000_000)
            .send()
            .unwrap();

        let maker_ata_a_account = program.get_account(&maker_ata_a).unwrap();
        let maker_ata_a_data =
            spl_token::state::Account::unpack(&maker_ata_a_account.data).unwrap();
        let maker_ata_amount = maker_ata_a_data.amount;

        let make_instruction = Instruction {
            program_id: solana_escrow::id(),
            accounts: solana_escrow::accounts::MakeAccounts {
                maker,
                mint_a,
                mint_b,
                maker_ata_a,
                escrow,
                vault,
                associated_token_program: ASSOCIATED_TOKEN_PROGRAM_ID,
                token_program: TOKEN_PROGRAM_ID,
                system_program: SYSTEM_PROGRAM_ID,
            }
            .to_account_metas(None),
            data: solana_escrow::instruction::Make {
                seed: 442u64,
                deposit: 10,
                receive: 10,
            }
            .data(),
        };

        let message = Message::new(&[make_instruction], Some(&payer.pubkey()));
        let recent_blockhash = program.latest_blockhash();
        let transaction = Transaction::new(&[&payer], message, recent_blockhash);
        let tx = program.send_transaction(transaction).unwrap();
        msg!("\n\nMake transaction successful");
        msg!("CUs Consumed: {}", tx.compute_units_consumed);

        let vault_account = program.get_account(&vault).unwrap();
        let vault_data = spl_token::state::Account::unpack(&vault_account.data).unwrap();
        assert_eq!(vault_data.amount, 10);

        let escrow_account = program.get_account(&escrow).unwrap();
        let escrow_data =
            solana_escrow::state::Escrow::try_deserialize(&mut escrow_account.data.as_ref())
                .unwrap();
        assert_eq!(escrow_data.seed, 442u64);
        assert_eq!(escrow_data.maker, maker);
        assert_eq!(escrow_data.receive, 10);

        let refund_instruction = Instruction {
            program_id: solana_escrow::id(),
            accounts: solana_escrow::accounts::RefundAccounts {
                maker,
                mint_a,
                maker_ata_a,
                escrow,
                vault,
                token_program: TOKEN_PROGRAM_ID,
                system_program: SYSTEM_PROGRAM_ID,
            }
            .to_account_metas(None),
            data: solana_escrow::instruction::Refund {}.data(),
        };

        let message = Message::new(&[refund_instruction], Some(&payer.pubkey()));
        let recent_blockhash = program.latest_blockhash();
        let transaction = Transaction::new(&[&payer], message, recent_blockhash);
        let tx = program.send_transaction(transaction).unwrap();
        msg!("\n\nRefund transaction successful");
        msg!("CUs Consumed: {}", tx.compute_units_consumed);

        let maker_ata_a_account = program.get_account(&maker_ata_a).unwrap();
        let maker_ata_a_data =
            spl_token::state::Account::unpack(&maker_ata_a_account.data).unwrap();
        assert_eq!(maker_ata_a_data.amount, maker_ata_amount);

        let vault_account = program.get_account(&vault);
        assert!(vault_account.is_none(), "Vault is closed");
    }
}
