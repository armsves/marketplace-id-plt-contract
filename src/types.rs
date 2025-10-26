//! Type definitions for the marketplace smart contract.

use concordium_std::*;

/// Unique identifier for products
pub type ProductId = u64;

/// Unique identifier for sales
pub type SaleId = u64;

/// Product information
#[derive(Serialize, SchemaType, Clone)]
pub struct Product {
    pub id: ProductId,
    pub name: String,
    pub description: String,
    pub price: Amount,
    pub image_url: String,
    pub owner: AccountAddress,
    pub active: bool,
}

/// Sale information
#[derive(Serialize, SchemaType, Clone, Copy)]
pub struct Sale {
    pub sale_id: SaleId,
    pub product_id: ProductId,
    pub quantity: u32,
    pub price: Amount,
    pub buyer_address: AccountAddress,
    pub timestamp: Timestamp,
    pub completed: bool,
}

/// Parameters for adding a new product
#[derive(Serialize, SchemaType)]
pub struct AddProductParams {
    pub name: String,
    pub description: String,
    pub price: Amount,
    pub image_url: String,
    pub owner: AccountAddress,
}

/// Parameters for creating a sale
#[derive(Serialize, SchemaType)]
pub struct CreateSaleParams {
    pub product_id: ProductId,
    pub quantity: u32,
    pub price: Amount,
}