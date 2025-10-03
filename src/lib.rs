use bs58;
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    hash::hash,
    instruction::{AccountMeta, Instruction},
    message::Message,
    pubkey::Pubkey,
    signature::{read_keypair_file, Keypair, Signer},
    transaction::Transaction,
};
use solana_system_interface::{instruction::transfer, program as system_program};
use std::io::{self, BufRead};
use std::str::FromStr;

#[cfg(test)]
mod tests {
    use super::*;

    const RPC_URL: &str = "https://api.devnet.solana.com";

    #[test]
    fn keygen() {
        // Create a new keypair (wallet)
        let kp = Keypair::new();

        // Print the public key of the wallet
        println!("You've generated a new Solana wallet: {}\n", kp.pubkey());

        // Print the private key bytes in JSON array format so user can save
        println!("To save your wallet, copy and paste the following into a JSON file:");
        println!("{:?}", kp.to_bytes());
    }

    #[test]
    fn base58_to_wallet() {
        // Prompt the user to enter a Base58-encoded private key
        println!("Input your private key as a base58 string:");

        // Read user input from stdin
        let stdin = io::stdin();
        let base58 = stdin.lock().lines().next().unwrap().unwrap();

        // Decode the Base58 string to a byte vector (wallet format)
        let wallet = bs58::decode(base58).into_vec().unwrap();

        // Print the byte array wallet
        println!("Your wallet file format is:");
        println!("{:?}", wallet);
    }

    #[test]
    fn wallet_to_base58() {
        // Prompt user for JSON array representing private key bytes
        println!("Input your private key as a JSON byte array (e.g. [12,34,...]):");

        // Read input and parse the JSON array into a vector of u8
        let stdin = io::stdin();
        let wallet = stdin
            .lock()
            .lines()
            .next()
            .unwrap()
            .unwrap()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split(',')
            .map(|s| s.trim().parse::<u8>().unwrap())
            .collect::<Vec<u8>>();

        // Encode the byte array back to Base58 format
        let base58 = bs58::encode(wallet).into_string();

        // Print the Base58 string
        println!("Your Base58-encoded private key is:");
        println!("{:?}", base58);
    }

    #[test]
    fn claim_airdrop() {
        // Load the keypair from a JSON wallet file
        let keypair = read_keypair_file("dev-wallet.json").expect("Couldn't find wallet file");

        // Establish connection to Solana Devnet
        let client = RpcClient::new(RPC_URL);

        // Request 2 SOL airdrop (2_000_000_000 lamports)
        match client.request_airdrop(&keypair.pubkey(), 2_000_000_000u64) {
            Ok(sig) => {
                println!("Success! Check your TX here:");
                println!("https://explorer.solana.com/tx/{}?cluster=devnet", sig);
            }
            Err(err) => {
                println!("Airdrop failed: {}", err);
            }
        }
    }

    #[test]
    fn transfer_sol() {
        // Load the keypair for sending SOL
        let keypair = read_keypair_file("dev-wallet.json").expect("Couldn't find wallet file");

        // Generate a signature to prove ownership
        let pubkey = keypair.pubkey();
        let message_bytes = b"I verify my Solana Keypair!";
        let sig = keypair.sign_message(message_bytes);
        let sig_hashed = hash(sig.as_ref());

        // Verify the signature using the public key
        match sig.verify(&pubkey.to_bytes(), &sig_hashed.to_bytes()) {
            true => println!("Signature verified"),
            false => println!("Verification failed"),
        }

        // Recipient public key
        let to_pubkey = Pubkey::from_str("GkMoxpBcedWar2Y9U6JEd6MWdaTNAq1s2Tscwiidu4u6").unwrap();

        // Create an RPC client
        let rpc_client = RpcClient::new(RPC_URL);

        // Fetch the recent blockhash for transaction
        let recent_blockhash = rpc_client
            .get_latest_blockhash()
            .expect("Failed to get recent blockhash");

        // Build a simple transaction to send 0.001 SOL
        let transaction = Transaction::new_signed_with_payer(
            &[transfer(&keypair.pubkey(), &to_pubkey, 1_000_000)],
            Some(&keypair.pubkey()),
            &vec![&keypair],
            recent_blockhash,
        );

        // Send and confirm transaction
        let signature = rpc_client
            .send_and_confirm_transaction(&transaction)
            .expect("Failed to send transaction");
        println!(
            "Success! Check out your TX here: https://explorer.solana.com/tx/{}/?cluster=devnet",
            signature
        );

        // Fetch current balance of the sender
        let balance = rpc_client
            .get_balance(&keypair.pubkey())
            .expect("Failed to get balance");

        // Build a mock transaction to calculate transaction fee
        let message = Message::new_with_blockhash(
            &[transfer(&keypair.pubkey(), &to_pubkey, balance)],
            Some(&keypair.pubkey()),
            &recent_blockhash,
        );

        // Estimate transaction fee
        let fee = rpc_client
            .get_fee_for_message(&message)
            .expect("Failed to get fee calculator");

        // Build a transaction to send entire balance minus fee
        let transaction = Transaction::new_signed_with_payer(
            &[transfer(&keypair.pubkey(), &to_pubkey, balance - fee)],
            Some(&keypair.pubkey()),
            &vec![&keypair],
            recent_blockhash,
        );

        // Send the final transaction
        let signature = rpc_client
            .send_and_confirm_transaction(&transaction)
            .expect("Failed to send final transaction");
        println!(
            "Success! Entire balance transferred: https://explorer.solana.com/tx/{}/?cluster=devnet",
            signature
        );
    }

    #[test]
    fn submit_rs() {
        // Create a Solana RPC client
        let rpc_client = RpcClient::new(RPC_URL);

        // Load the signer keypair
        let signer = read_keypair_file("Turbin3-wallet.json").expect("Couldn't find wallet file");

        // Program and account public keys
        let mint = Keypair::new();
        let turbin3_prereq_program =
            Pubkey::from_str("TRBZyQHB3m68FGeVsqTK39Wm4xejadjVhP5MAZaKWDM").unwrap();
        let collection = Pubkey::from_str("5ebsp5RChCGK7ssRZMVMufgVZhd2kFbNaotcZ5UvytN2").unwrap();
        let mpl_core_program =
            Pubkey::from_str("CoREENxT6tW1HoK8ypY1SxRMZTcVPm7R94rH4PZNhX7d").unwrap();
        let system_program = system_program::id();

        // PDA
        let signer_pubkey = signer.pubkey();
        let seeds = &[b"prereqs", signer_pubkey.as_ref()];
        let (prereq_pda, _bump) = Pubkey::find_program_address(seeds, &turbin3_prereq_program);

        // PDA for authority account
        let authority_seeds = &[b"collection", collection.as_ref()];
        let (authority, _authority_bump) =
            Pubkey::find_program_address(authority_seeds, &turbin3_prereq_program);

        // Discriminator
        let data = vec![77, 124, 82, 163, 21, 133, 181, 206];

        // Metadata
        let accounts = vec![
            AccountMeta::new(signer.pubkey(), true),     // user signer
            AccountMeta::new(prereq_pda, false),         // PDA account
            AccountMeta::new(mint.pubkey(), true),       // mint keypair
            AccountMeta::new(collection, false),         // collection
            AccountMeta::new_readonly(authority, false), // authority (PDA)
            AccountMeta::new_readonly(mpl_core_program, false), // mpl core program
            AccountMeta::new_readonly(system_program, false), // system program
        ];

        // Recent blockhash
        let blockhash = rpc_client
            .get_latest_blockhash()
            .expect("Failed to get recent blockhash");

        // Build the transaction
        let instruction = Instruction {
            program_id: turbin3_prereq_program,
            accounts,
            data,
        };

        // Create and sign the transaction
        let transaction = Transaction::new_signed_with_payer(
            &[instruction],
            Some(&signer.pubkey()),
            &[&signer, &mint],
            blockhash,
        );

        // Send and confirm the transaction
        let signature = rpc_client
            .send_and_confirm_transaction(&transaction)
            .expect("Failed to send transaction");
        println!(
            "Success! Check out your TX here:\nhttps://explorer.solana.com/tx/{}/?cluster=devnet",
            signature
        );
    }
}
