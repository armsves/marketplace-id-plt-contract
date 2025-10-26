//! Error types for the marketplace smart contract.

use concordium_std::*;

/// Errors that may be emitted by the marketplace smart contract.
#[derive(Serialize, Debug, PartialEq, Eq, Reject, SchemaType)]
pub enum MarketplaceError {
    /// Failed to parse the parameter.
    #[from(ParseError)]
    ParseParams,
    /// Product not found
    ProductNotFound,
    /// Product is not active
    ProductNotActive,
    /// Only account addresses are allowed (not contract addresses)
    OnlyAccountsAllowed,
    /// Unauthorized access.
    Unauthorized,
    /// Sale not found.
    SaleNotFound,
    /// Insufficient funds.
    InsufficientFunds,
    /// Invalid quantity.
    InvalidQuantity,
    /// Invalid price.
    InvalidPrice,
}