use clap::Parser;
use libp2p::{
    core::muxing::StreamMuxerBox,
    core::transport::upgrade::Version,
    identity,
    mplex,
    noise::{self, NoiseConfig, X25519Spec},
    tcp::TokioTcpConfig,
    tcp::TokioTcpTransport,
    tls,
    yamux,
    Transport,
    PeerId,
};
use log::{info, LevelFilter};
use std::error::Error;
use std::path::PathBuf;
use tokio::sync::mpsc;
use webcoin_core::{Blockchain, Transaction};

#[derive(Parser, Debug)]
#[clap(name = "webcoin-node", version = "0.1.0")]
struct Cli {
    /// Path to the data directory
    #[clap(short, long, default_value = "./data")]
    data_dir: PathBuf,

    /// Enable debug logging
    #[clap(short, long)]
    debug: bool,

    /// Network port to listen on
    #[clap(short, long, default_value = "0")]
    port: u16,

    /// Bootstrap nodes to connect to
    #[clap(long, multiple_values = true)]
    bootstrap: Vec<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    
    // Initialize logging
    let log_level = if cli.debug {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    };
    
    env_logger::Builder::new()
        .filter_level(log_level)
        .init();
    
    info!("Starting WebCoin node...");
    
    // Create data directory if it doesn't exist
    if !cli.data_dir.exists() {
        std::fs::create_dir_all(&cli.data_dir)?;
    }
    
    // Initialize blockchain
    let blockchain_path = cli.data_dir.join("blockchain.db");
    let mut blockchain = Blockchain::load_or_create(&blockchain_path)?;
    
    // Initialize libp2p
    let local_key = identity::Keypair::generate_ed25519();
    let local_peer_id = PeerId::from(local_key.public());
    info!("Local peer id: {}", local_peer_id);
    
    // Set up transport
    let transport = TokioTcpConfig::new()
        .nodelay(true)
        .upgrade(Version::V1)
        .authenticate(
            NoiseConfig::xx(local_key.clone()).into_authenticated(&local_key),
        )
        .multiplex(yamux::Config::default())
        .map(|(peer, muxer), _| (peer, StreamMuxerBox::new(muxer)));
    
    // Set up network behaviour
    let (command_sender, command_receiver) = mpsc::channel(32);
    let (event_sender, mut event_receiver) = mpsc::channel(32);
    
    info!("Node started successfully!");
    
    // Main event loop
    loop {
        tokio::select! {
            event = event_receiver.recv() => {
                if let Some(event) = event {
                    handle_event(event, &mut blockchain).await;
                }
            }
            _ = tokio::signal::ctrl_c() => {
                info!("Shutting down...");
                break;
            }
        }
    }
    
    // Save blockchain state before exiting
    blockchain.save()?;
    
    Ok(())
}

async fn handle_event(event: NetworkEvent, blockchain: &mut Blockchain) {
    match event {
        NetworkEvent::NewBlock(block) => {
            // Validate and add block to the blockchain
            if let Err(e) = blockchain.add_block(block).await {
                log::error!("Failed to add block: {}", e);
            }
        },
        NetworkEvent::NewTransaction(tx) => {
            // Add transaction to mempool
            if let Err(e) = blockchain.add_transaction(tx).await {
                log::warn!("Invalid transaction: {}", e);
            }
        },
    }
}

enum NetworkEvent {
    NewBlock(webcoin_core::Block),
    NewTransaction(Transaction),
}
