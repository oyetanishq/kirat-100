use std::str::FromStr;

use axum::{response::IntoResponse, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::net::TcpListener;
use base64::{engine::general_purpose, Engine};
use solana_sdk::{bs58, instruction::AccountMeta, pubkey::Pubkey, signature::Keypair, signer::Signer, system_instruction};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/keypair", post(question_1))
        .route("/token/create", post(question_2))
        .route("/send/sol", post(question_4));

    let listener = TcpListener::bind("0.0.0.0:3001").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn question_1() -> impl IntoResponse {
    let keypair = Keypair::new();

    let pubkey_b58  = keypair.pubkey().to_string();
    let secret_b58  = bs58::encode(keypair.to_bytes()).into_string();

    Json(json!({
        "success": true,
        "data": {
            "pubkey": pubkey_b58,
            "secret": secret_b58
        }
    }))
}


use spl_token::{
    instruction as token_instruction,
    ID as TOKEN_PROGRAM_ID,
};

#[derive(Deserialize)]
struct InitMintRequest {
    mintAuthority: String,
    mint: String,
    decimals: u8,
}

#[derive(Serialize)]
struct AccountSpec {
    pubkey: String,
    is_signer: bool,
    is_writable: bool,
}

#[derive(Serialize)]
struct InitMintData {
    program_id: String,
    accounts: Vec<AccountSpec>,
    instruction_data: String,
}

#[derive(Serialize)]
#[serde(untagged)]
enum InitMintResponse {
    Success { success: bool, data: InitMintData },
    Error { success: bool, error: String },
}

async fn question_2(Json(body): Json<InitMintRequest>) -> impl IntoResponse {
    if body.mint.is_empty()
        || body.mintAuthority.is_empty()
        || body.mint.is_empty()
        || body.decimals == 0
    {
        return Json(InitMintResponse::Error {
            success: false,
            error: "Description of error".to_string()
          });
    }

    let mint          = body.mint.parse::<Pubkey>().expect("invalid mint key");
    let mint_authority = body
        .mintAuthority
        .parse::<Pubkey>()
        .expect("invalid authority key");

    let ix = token_instruction::initialize_mint(
        &TOKEN_PROGRAM_ID,
        &mint,
        &mint_authority,
        None,
        body.decimals,
    )
    .expect("should build cleanly");

    let accounts: Vec<AccountSpec> = ix
        .accounts
        .iter()
        .map(|meta: &AccountMeta| AccountSpec {
            pubkey: meta.pubkey.to_string(),
            is_signer: meta.is_signer,
            is_writable: meta.is_writable,
        })
        .collect();

    let data_b64 = general_purpose::STANDARD.encode(ix.data);

    Json(InitMintResponse::Success {
        success: true,
        data: InitMintData {
            program_id: ix.program_id.to_string(),
            accounts,
            instruction_data: data_b64,
        },
    })

}


#[derive(Deserialize)]
struct SendSolRequest {
    from: String,
    to: String,
    lamports: u64,
}

#[derive(Serialize)]
struct SendSolData {
    program_id: String,
    accounts: Vec<String>,
    instruction_data: String,
}

#[derive(Serialize)]
#[serde(untagged)]
enum SendSolResponse {
    Success { success: bool, data: SendSolData },
    Error { success: bool, error: String },
}

async fn question_4(Json(req): Json<SendSolRequest>) -> Json<SendSolResponse> {
    if req.lamports == 0 {
        return Json(SendSolResponse::Error { success: false, error: "Lamports must be greater than zero".into() });
    }
    let from = Pubkey::from_str(&req.from);
    let to = Pubkey::from_str(&req.to);
    if let (Ok(from), Ok(to)) = (from, to) {
        let ix = system_instruction::transfer(&from, &to, req.lamports);
        let encoded = general_purpose::STANDARD.encode(ix.data.clone());
        let accounts = ix.accounts.iter().map(|a| a.pubkey.to_string()).collect();
        return Json(SendSolResponse::Success { success: true, data: SendSolData { program_id: ix.program_id.to_string(), accounts, instruction_data: encoded } });
    }
    Json(SendSolResponse::Error { success: false, error: "Invalid input".into() })
}