use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use hex;
use serde::{Deserialize, Serialize};
use std::env;
use std::str::FromStr;
use web3::{
    contract::{Contract, Options},
    types::{Address, H160, U256},
    Transport, Web3,
};

#[derive(Deserialize)]
struct FaucetRequest {
    address: String,
}

#[derive(Serialize)]
struct FaucetResponse {
    success: bool,
    message: String,
    tx_hash: Option<String>,
}

async fn handle_faucet(
    web3: web::Data<Web3<web3::transports::Http>>,
    contract: web::Data<Contract<web3::transports::Http>>,
    req: web::Json<FaucetRequest>,
) -> impl Responder {
    let to_address = match H160::from_str(&req.address) {
        Ok(addr) => addr,
        Err(_) => {
            return HttpResponse::BadRequest().json(FaucetResponse {
                success: false,
                message: "Invalid address format".to_string(),
                tx_hash: None,
            })
        }
    };

    let amount = U256::from(1_000_000); // 1 WEB
    let faucet_address = env::var("FAUCET_ADDRESS")
        .expect("FAUCET_ADDRESS must be set")
        .parse::<Address>()
        .expect("Invalid FAUCET_ADDRESS");

    let result = contract
        .call("transfer", (to_address, amount), faucet_address, Options::default())
        .await;

    match result {
        Ok(tx_hash) => {
            let tx_hash_hex = format!("0x{}", hex::encode(tx_hash.as_bytes()));
            HttpResponse::Ok().json(FaucetResponse {
                success: true,
                message: "Tokens sent successfully".to_string(),
                tx_hash: Some(tx_hash_hex),
            })
        }
        Err(e) => {
            log::error!("Error sending tokens: {:?}", e);
            HttpResponse::InternalServerError().json(FaucetResponse {
                success: false,
                message: format!("Failed to send tokens: {}", e),
                tx_hash: None,
            })
        }
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logger
    env_logger::init();

    // Load environment variables
    let rpc_url = env::var("RPC_URL").expect("RPC_URL must be set");
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let contract_address = env::var("CONTRACT_ADDRESS").expect("CONTRACT_ADDRESS must be set");

    // Initialize web3
    let transport = web3::transports::Http::new(&rpc_url).expect("Failed to create transport");
    let web3 = web3::Web3::new(transport);

    // Load contract ABI (simplified for example)
    let contract_abi = include_bytes!("../contracts/WebCoin.json");
    let contract_address = contract_address.parse::<Address>().expect("Invalid contract address");
    let contract = Contract::from_json(
        web3.eth(),
        contract_address,
        contract_abi,
    ).expect("Failed to create contract");

    // Start HTTP server
    let server = HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(web3.clone()))
            .app_data(web::Data::new(contract.clone()))
            .route("/faucet", web::post().to(handle_faucet))
            .route("/health", web::get().to(|| async { "OK" }))
    })
    .bind(format!("0.0.0.0:{}", port))?
    .run();

    println!("Faucet server running on port {}", port);
    server.await
}
