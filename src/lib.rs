//! # Marketplace Smart Contract
//! A Concordium smart contract for managing products and sales in a marketplace.

#![cfg_attr(not(feature = "std"), no_std)]

use concordium_std::*;
//use core::fmt::Debug;

pub mod types;
pub mod error;

use types::*;
use error::*;

/// The state of the marketplace smart contract.
#[derive(Serial, DeserialWithState)]
#[concordium(state_parameter = "S")]
pub struct State<S = StateApi> {
    /// Map of product ID to product details
    products: StateMap<ProductId, Product, S>,
    /// Map of sale ID to sale details
    sales: StateMap<SaleId, Sale, S>,
    /// Counter for generating unique product IDs
    next_product_id: ProductId,
    /// Counter for generating unique sale IDs
    next_sale_id: SaleId,
    /// Contract owner
    owner: AccountAddress,
}

/// Initialize parameters for the contract
#[derive(Serialize, SchemaType)]
pub struct InitParams {
    /// Initial owner of the contract
    owner: AccountAddress,
}

/// Creates a new instance of the marketplace smart contract.
#[init(contract = "marketplace", parameter = "InitParams")]
fn init(ctx: &InitContext, state_builder: &mut StateBuilder) -> InitResult<State> {
    let params: InitParams = ctx.parameter_cursor().get()?;
    
    let state = State {
        products: state_builder.new_map(),
        sales: state_builder.new_map(),
        next_product_id: 1,
        next_sale_id: 1,
        owner: params.owner,
    };
    
    Ok(state)
}

/// Add a new product to the marketplace.
#[receive(
    contract = "marketplace",
    name = "add_product",
    parameter = "AddProductParams",
    error = "MarketplaceError",
    mutable
)]
fn add_product(ctx: &ReceiveContext, host: &mut Host<State>) -> Result<ProductId, MarketplaceError> {
    // Only owner can add products
    ensure!(
        ctx.sender().matches_account(&host.state().owner),
        MarketplaceError::Unauthorized
    );

    let params: AddProductParams = ctx.parameter_cursor().get()?;
    let state = host.state_mut();
    
    let product_id = state.next_product_id;
    let product = Product {
        id: product_id,
        name: params.name,
        description: params.description,
        price: params.price,
        image_url: params.image_url,
        owner: params.owner,
        active: true,
    };

    let _ = state.products.insert(product_id, product);
    state.next_product_id += 1;

    Ok(product_id)
}

/// Create a new sale.
#[receive(
    contract = "marketplace",
    name = "create_sale",
    parameter = "CreateSaleParams",
    error = "MarketplaceError",
    mutable
)]
fn create_sale(ctx: &ReceiveContext, host: &mut Host<State>) -> Result<SaleId, MarketplaceError> {
    let params: CreateSaleParams = ctx.parameter_cursor().get()?;
    let state = host.state_mut();

    // Check if product exists
    let product = state.products.get(&params.product_id)
        .ok_or(MarketplaceError::ProductNotFound)?;

    ensure!(product.active, MarketplaceError::ProductNotActive);

    // Extract AccountAddress from sender
    let buyer_address = match ctx.sender() {
        Address::Account(account_addr) => account_addr,
        Address::Contract(_) => return Err(MarketplaceError::OnlyAccountsAllowed),
    };

    let sale_id = state.next_sale_id;
    let sale = Sale {
        sale_id,
        product_id: params.product_id,
        quantity: params.quantity,
        price: params.price,
        buyer_address,
        timestamp: ctx.metadata().slot_time(),
        completed: false,
    };

    let _ = state.sales.insert(sale_id, sale);
    state.next_sale_id += 1;

    Ok(sale_id)
}

/// Get product by ID.
#[receive(
    contract = "marketplace",
    name = "get_product",
    parameter = "ProductId",
    return_value = "Product"
)]
fn get_product(_ctx: &ReceiveContext, host: &Host<State>) -> ReceiveResult<Product> {
    let product_id: ProductId = _ctx.parameter_cursor().get()?;
    
    host.state()
        .products
        .get(&product_id)
        .map(|product_ref| (*product_ref).clone())
        .ok_or_else(|| Reject::from(MarketplaceError::ProductNotFound))
}

/// Get sale by ID.
#[receive(
    contract = "marketplace",
    name = "get_sale",
    parameter = "SaleId",
    return_value = "Sale"
)]
fn get_sale(_ctx: &ReceiveContext, host: &Host<State>) -> ReceiveResult<Sale> {
    let sale_id: SaleId = _ctx.parameter_cursor().get()?;
    
    host.state()
        .sales
        .get(&sale_id)
        .map(|sale_ref| sale_ref.clone())
        .ok_or_else(|| Reject::from(MarketplaceError::SaleNotFound))
}

/// Get all products.
#[receive(
    contract = "marketplace",
    name = "get_all_products",
    return_value = "Vec<Product>"
)]
fn get_all_products(_ctx: &ReceiveContext, host: &Host<State>) -> ReceiveResult<Vec<Product>> {
    let products: Vec<Product> = host.state()
        .products
        .iter()
        .map(|(_, product)| product.clone())
        .collect();
    
    Ok(products)
}

/// Get all sales.
#[receive(
    contract = "marketplace",
    name = "get_all_sales",
    return_value = "Vec<Sale>"
)]
fn get_all_sales(_ctx: &ReceiveContext, host: &Host<State>) -> ReceiveResult<Vec<Sale>> {
    let sales: Vec<Sale> = host.state()
        .sales
        .iter()
        .map(|(_, sale)| sale.clone())
        .collect();
    
    Ok(sales)
}

