#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use anchor_lang::Discriminator;
    use anchor_lang::{
        prelude::Clock, solana_program::program_pack::Pack, AccountDeserialize, InstructionData,
        Key, ToAccountMetas,
    };
    use anchor_spl::associated_token::{
        self,
        spl_associated_token_account::{self, tools::account},
    };
    use litesvm::LiteSVM;
    use litesvm_token::{spl_token, CreateAssociatedTokenAccount, CreateMint, MintTo};
    use solana_account::Account;
    use solana_address::Address;
    use solana_instruction::Instruction;
    use solana_keypair::Keypair;
    use solana_message::Message;
    use solana_native_token::LAMPORTS_PER_SOL;
    use solana_pubkey::Pubkey;
    use solana_rpc_client::rpc_client::RpcClient;
    use solana_signer::Signer;

    use litesvm_token::spl_token::ID as TOKEN_PROGRAM_ID;
    use solana_sdk_ids::system_program::ID as SYSTEM_PROGRAM_ID;
    use solana_transaction::Transaction;

    struct TestConfig {
        svm: LiteSVM,
        payer: Keypair,
        maker: Pubkey,
        taker: Keypair,
        mint_a: Pubkey,
        mint_b: Pubkey,
        maker_ata_a: Pubkey,
        maker_ata_b: Pubkey,
        taker_ata_a: Pubkey,
        taker_ata_b: Pubkey,
        escrow: Pubkey,
        vault: Pubkey,
        associated_token_program: Pubkey,
        token_program: Pubkey,
        system_program: Pubkey,
    }

    impl TestConfig {
        pub fn make(&mut self, amount: u64, seed: u64) {
            let ix = Instruction {
                program_id: PROGRAM_ID,
                accounts: crate::accounts::Make {
                    maker: self.maker,
                    mint_a: self.mint_a,
                    mint_b: self.mint_b,
                    maker_ata_a: self.maker_ata_a,
                    escrow: self.escrow,
                    vault: self.vault,
                    associated_token_program: self.associated_token_program,
                    token_program: self.token_program,
                    system_program: self.system_program,
                }
                .to_account_metas(None),
                data: crate::instruction::Make {
                    amount: amount,
                    seed: 123u64,
                }
                .data(),
            };

            let message = Message::new(&[ix], Some(&self.payer.pubkey()));

            let tx = Transaction::new(&[&self.payer], message, self.svm.latest_blockhash());

            let result = self.svm.send_transaction(tx).unwrap();
            for log in &result.logs {
                println!("{}", log);
            }
            println!("{}", result.pretty_logs());

            // Log transaction details
            println!("\n\nMake transaction sucessfull");
            println!("CUs Consumed: {}", result.compute_units_consumed);
            println!("Tx Signature: {}", result.signature);
        }

        pub fn take(&mut self) {
            let ix = Instruction {
                program_id: PROGRAM_ID,
                accounts: crate::accounts::Take {
                    taker: self.taker.pubkey(),
                    maker: self.maker,
                    mint_a: self.mint_a,
                    mint_b: self.mint_b,
                    taker_ata_a: self.taker_ata_a,
                    taker_ata_b: self.taker_ata_b,
                    maker_ata_b: self.maker_ata_b,
                    escrow: self.escrow,
                    vault: self.vault,
                    associated_token_program: self.associated_token_program,
                    token_program: self.token_program,
                    system_program: self.system_program,
                }
                .to_account_metas(None),
                data: crate::instruction::Take {}.data(),
            };

            let message = Message::new(&[ix], Some(&self.taker.pubkey()));
            let tx = Transaction::new(&[&self.taker], message, self.svm.latest_blockhash());

            let result = self.svm.send_transaction(tx).unwrap();
            for log in &result.logs {
                println!("{}", log);
            }
            println!("{}", result.pretty_logs());

            // Log transaction details
            println!("\n\nMake transaction sucessfull");
            println!("CUs Consumed: {}", result.compute_units_consumed);
            println!("Tx Signature: {}", result.signature);
        }

        pub fn refund(&mut self) {
            let ix = Instruction {
                program_id: PROGRAM_ID,
                accounts: crate::accounts::Refund {
                    maker: self.maker,
                    mint_a: self.mint_a,
                    mint_b: self.mint_b,
                    maker_ata_a: self.maker_ata_a,
                    escrow: self.escrow,
                    vault: self.vault,
                    token_program: self.token_program,
                    system_program: self.system_program,
                }
                .to_account_metas(None),
                data: crate::instruction::Refund {}.data(),
            };

            let messsage = Message::new(&[ix], Some(&self.maker));

            let tx = Transaction::new(&[&self.payer], messsage, self.svm.latest_blockhash());

            let result = self.svm.send_transaction(tx).unwrap();
            for log in &result.logs {
                println!("{}", log);
            }
            println!("{}", result.pretty_logs());

            // Log transaction details
            println!("\n\nMake transaction sucessfull");
            println!("CUs Consumed: {}", result.compute_units_consumed);
            println!("Tx Signature: {}", result.signature);
        }

        pub fn assert_vault(&self, amount: u64) {
            let vault_account = self.svm.get_account(&self.vault).unwrap();
            let vault_data = spl_token::state::Account::unpack(&vault_account.data).unwrap();

            assert_eq!(vault_data.amount, amount);
            assert_eq!(vault_data.owner, self.escrow);
            assert_eq!(vault_data.mint, self.mint_a);
        }

        pub fn assert_escrow(&self, amount: u64) {
            let escrow_account = self.svm.get_account(&self.escrow).unwrap();
            println!("Escrow owner: {}", escrow_account.owner);
            println!("Program ID: {}", PROGRAM_ID);
            println!("Data length: {}", escrow_account.data.len());

            let escrow_data =
                crate::state::Escrow::try_deserialize(&mut escrow_account.data.as_ref()).unwrap();
            assert_eq!(escrow_data.amount, amount);
            assert_eq!(escrow_data.seed, 123u64);
            assert_eq!(escrow_data.mint_a, self.mint_a);
            assert_eq!(escrow_data.mint_b, self.mint_b);
            assert_eq!(escrow_data.maker, self.maker);
        }

        pub fn assert_ata(&self, owner: &Pubkey, mint: &Pubkey, ata: &Pubkey, amount: u64) {
            let ata_account = self.svm.get_account(ata).unwrap();
            let ata_data = spl_token::state::Account::unpack(&ata_account.data).unwrap();

            assert_eq!(ata_data.amount, amount);
            assert_eq!(ata_data.owner, *owner);
            assert_eq!(ata_data.mint, *mint);
        }
    }

    static PROGRAM_ID: Pubkey = crate::ID;

    fn setup() -> TestConfig {
        println!("PROGRAM_ID: {}", PROGRAM_ID);

        let mut svm = LiteSVM::new();
        let payer = Keypair::new();

        svm.airdrop(&payer.pubkey(), 10 * LAMPORTS_PER_SOL)
            .expect("Failed to airdrop SOL to payer");

        let program_bytes = include_bytes!("../../../../target/deploy/anchor_escrow.so");
        svm.add_program(PROGRAM_ID, program_bytes);

        let maker = payer.pubkey();

        let mint_a = CreateMint::new(&mut svm, &payer)
            .decimals(6)
            .authority(&maker)
            .send()
            .unwrap();
        println!("Mint A is created! , {} ", mint_a);

        let mint_b = CreateMint::new(&mut svm, &payer)
            .decimals(6)
            .authority(&maker)
            .send()
            .unwrap();
        println!("Mint B is created!, {}", mint_b);

        let maker_ata_a = CreateAssociatedTokenAccount::new(&mut svm, &payer, &mint_a)
            .owner(&maker)
            .send()
            .unwrap();
        println!("Maker ATA A: {}\n", maker_ata_a);

        let maker_ata_b = CreateAssociatedTokenAccount::new(&mut svm, &payer, &mint_b)
            .owner(&maker)
            .send()
            .unwrap();
        println!("Maker ATA B: {}\n", maker_ata_b);

        let escrow = Pubkey::find_program_address(
            &[
                b"escrow",
                mint_a.key().as_ref(),
                mint_b.key().as_ref(),
                maker.key().as_ref(),
            ],
            &PROGRAM_ID,
        )
        .0;
        println!("Escrow PDA : {}\n", escrow);

        let vault = associated_token::get_associated_token_address(&escrow, &mint_a.key());
        println!("Escrow's ATA : {} \n", vault);

        let associated_token_program = spl_associated_token_account::ID;
        let token_program = TOKEN_PROGRAM_ID;
        let system_program_account = SYSTEM_PROGRAM_ID;

        MintTo::new(&mut svm, &payer, &mint_a.key(), &maker_ata_a, 1000000000)
            .send()
            .unwrap();

        let taker = Keypair::new();

        svm.airdrop(&taker.pubkey(), 10 * LAMPORTS_PER_SOL)
            .expect("Failed to airdrop SOL to taker");

        let taker_ata_a = CreateAssociatedTokenAccount::new(&mut svm, &taker, &mint_a)
            .owner(&taker.pubkey())
            .send()
            .unwrap();
        println!("Taker ATA A: {}\n", taker_ata_a);

        let taker_ata_b = CreateAssociatedTokenAccount::new(&mut svm, &taker, &mint_b)
            .owner(&taker.pubkey())
            .send()
            .unwrap();
        println!("Taker ATA B: {}\n", taker_ata_b);

        MintTo::new(&mut svm, &payer, &mint_b.key(), &taker_ata_b, 1000000000)
            .send()
            .unwrap();

        TestConfig {
            svm,
            payer,
            maker,
            taker,
            taker_ata_a,
            taker_ata_b,
            mint_a,
            mint_b,
            maker_ata_a,
            maker_ata_b,
            escrow,
            vault,
            associated_token_program,
            token_program,
            system_program: system_program_account,
        }
    }

    #[test]
    fn test_make() {
        let mut test_config: TestConfig = setup();
        let transfer_amount: u64 = 10; // 10 tokens

        // since this is make we need to verify that we have tokens of vault and maker_ata_a

        test_config.make(transfer_amount, 123u64);

        test_config.assert_vault(transfer_amount);
        test_config.assert_ata(
            &test_config.maker,
            &test_config.mint_a,
            &test_config.maker_ata_a,
            999999990,
        );
        test_config.assert_escrow(transfer_amount);
    }

    #[test]
    fn test_take_delay() {
        const FIVE_DAYS: i64 = 5 * 24 * 60 * 60;

        let mut test_config: TestConfig = setup();
        let transfer_amount: u64 = 10; // 10 tokens

        test_config.make(transfer_amount, 123u64);

        test_config.assert_vault(transfer_amount);
        test_config.assert_ata(
            &test_config.maker,
            &test_config.mint_a,
            &test_config.maker_ata_a,
            999999990,
        );
        test_config.assert_escrow(transfer_amount);

        // advance time past 5 days
        test_config.svm.warp_to_slot(5 * 24 * 60 * 60 / 400);
        test_config.svm.set_sysvar(&Clock {
            unix_timestamp: FIVE_DAYS + 1,
            ..Default::default()
        });
        test_config.take();

        println!("From Taker_Ata_a -> Maker_Ata_a");
        test_config.assert_ata(
            &test_config.taker.pubkey(),
            &test_config.mint_b,
            &test_config.taker_ata_b,
            999999990,
        );
        test_config.assert_ata(
            &test_config.taker.pubkey(),
            &test_config.mint_a,
            &test_config.taker_ata_a,
            10,
        );
        test_config.assert_ata(
            &test_config.maker,
            &test_config.mint_b,
            &test_config.maker_ata_b,
            10,
        );
    }
    // #[test]
    // fn test_take() {

    //     let mut test_config:TestConfig = setup();
    //     let transfer_amount: u64 = 10; // 10 tokens

    //     test_config.make(transfer_amount, 123u64);

    //     test_config.assert_vault(transfer_amount);
    //     test_config.assert_ata(&test_config.maker,&test_config.mint_a,&test_config.maker_ata_a,999999990);
    //     test_config.assert_escrow(transfer_amount);

    //     println!("From Taker_Ata_a -> Maker_Ata_a");
    //     test_config.assert_ata(&test_config.taker.pubkey(), &test_config.mint_b, &test_config.taker_ata_b, 999999990);
    //     test_config.assert_ata(&test_config.taker.pubkey(), &test_config.mint_a, &test_config.taker_ata_a, 10);
    //     test_config.assert_ata(&test_config.maker, &test_config.mint_b, &test_config.maker_ata_b, 10);
    // }

    #[test]
    fn refund() {
        let mut test_config: TestConfig = setup();
        let transfer_amount: u64 = 10; // 10 tokens

        // since this is make we need to verify that we have tokens of vault and maker_ata_a

        test_config.make(transfer_amount, 123u64);

        test_config.assert_vault(transfer_amount);
        test_config.assert_ata(
            &test_config.maker,
            &test_config.mint_a,
            &test_config.maker_ata_a,
            999999990,
        );
        test_config.assert_escrow(transfer_amount);

        test_config.refund();

        test_config.assert_ata(
            &test_config.maker,
            &test_config.mint_a,
            &test_config.maker_ata_a,
            1000000000,
        );
    }
}
