// Placeholder for LTP Convergence Layer

pub mod net;
pub mod proto;

// Future implementation will go here

use std::collections::HashMap;

use super::TransferResult;
use super::{ConvergenceLayerAgent, HelpStr};
use async_trait::async_trait;
use dtn7_codegen::cla;
use log::debug;
use tokio::sync::mpsc;

#[cla(ltp)]
#[derive(Debug, Clone)]
pub struct LtpConvergenceLayer {
    tx: mpsc::Sender<super::ClaCmd>,
}

impl LtpConvergenceLayer {
    pub fn new(_local_settings: Option<&HashMap<String, String>>) -> LtpConvergenceLayer {
        let (tx, mut rx) = mpsc::channel(1);
        tokio::spawn(async move {
            while let Some(cmd) = rx.recv().await {
                match cmd {
                    super::ClaCmd::Transfer(remote, _, reply) => {
                        debug!(
                            "LtpConvergenceLayer: received transfer command for {}",
                            remote
                        );
                        let _ = reply.send(TransferResult::Successful);
                    }
                    super::ClaCmd::Shutdown => {
                        debug!("LtpConvergenceLayer: received shutdown command");
                        break;
                    }
                }
            }
        });
        LtpConvergenceLayer { tx }
    }
}

#[async_trait]
impl ConvergenceLayerAgent for LtpConvergenceLayer {
    async fn setup(&mut self) {}

    fn port(&self) -> u16 {
        0
    }

    fn name(&self) -> &str {
        // my_name() is generated from cla proc macro attribute
        self.my_name()
    }

    fn channel(&self) -> tokio::sync::mpsc::Sender<super::ClaCmd> {
        self.tx.clone()
    }
}

impl HelpStr for LtpConvergenceLayer {}

impl std::fmt::Display for LtpConvergenceLayer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "ltp")
    }
}
