use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, PartialEq, Eq, Error)]
pub enum TradeError {
    #[error("Recursos insuficientes")]
    InsufficientFunds,
    #[error("Saldo máximo alcanzado")]
    Overflow,
    #[error("No queda espacio")]
    Full,
    #[error("Compra no disponible")]
    Unavailable,
    #[error("El objeto ya está equipado")]
    Duplicate,
}

#[derive(Debug, Clone, Copy)]
pub enum Reward {
    Kill { special: bool, critical: bool },
    Assist,
    Revive,
    Wave,
    Boss,
}

impl Reward {
    pub fn amount(self) -> u32 {
        match self {
            Self::Kill { special, critical } => {
                (if special { 200 } else { 50 }) + if critical { 20 } else { 0 }
            }
            Self::Assist => 25,
            Self::Revive => 300,
            Self::Wave => 500,
            Self::Boss => 2000,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Wallet {
    pub cash: u32,
}

impl Wallet {
    pub fn credit(&mut self, amount: u32) -> Result<(), TradeError> {
        self.cash = self.cash.checked_add(amount).ok_or(TradeError::Overflow)?;
        Ok(())
    }

    pub fn reward(&mut self, reward: Reward, income_multiplier: f32) -> Result<(), TradeError> {
        if !income_multiplier.is_finite() || income_multiplier < 0.0 {
            return Err(TradeError::Unavailable);
        }
        self.credit((reward.amount() as f32 * income_multiplier).round() as u32)
    }

    pub fn spend(&mut self, amount: u32) -> Result<(), TradeError> {
        self.cash = self
            .cash
            .checked_sub(amount)
            .ok_or(TradeError::InsufficientFunds)?;
        Ok(())
    }

    pub fn transfer_to(&mut self, recipient: &mut Self, amount: u32) -> Result<(), TradeError> {
        let balance = self
            .cash
            .checked_sub(amount)
            .ok_or(TradeError::InsufficientFunds)?;
        recipient.credit(amount)?;
        self.cash = balance;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct SharedScrap(pub u32);

impl SharedScrap {
    pub fn collect(&mut self, amount: u32) -> Result<(), TradeError> {
        self.0 = self.0.checked_add(amount).ok_or(TradeError::Overflow)?;
        Ok(())
    }

    pub fn spend(&mut self, amount: u32) -> Result<(), TradeError> {
        self.0 = self
            .0
            .checked_sub(amount)
            .ok_or(TradeError::InsufficientFunds)?;
        Ok(())
    }
}
