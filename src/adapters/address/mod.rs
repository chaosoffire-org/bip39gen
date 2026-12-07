mod bitcoin;
mod encoding;
mod ethereum;
mod secp256k1;
mod slip10;
mod solana;
mod tron;

use crate::ports::AddressScheme;

pub use bitcoin::Bitcoin;
pub use ethereum::Ethereum;
pub use solana::Solana;
pub use tron::Tron;

pub(crate) fn all_schemes() -> Vec<Box<dyn AddressScheme>> {
    vec![
        Box::new(Bitcoin),
        Box::new(Ethereum),
        Box::new(Solana),
        Box::new(Tron),
    ]
}
