use crate::helpers::get_current_timestamp;
use crate::helpers::get_str_or_default;
use crate::helpers::get_ttl_or_default;
use crate::types::cl::bytes::Bytes;
use crate::types::deploy_params::args_simple::ArgsSimple;
use crate::types::pricing_mode::PricingMode;
use crate::types::runtime_args::RuntimeArgs;
use casper_client::cli::TransactionStrParams as _TransactionStrParams;
use once_cell::sync::OnceCell;
#[cfg(feature = "js")]
use wasm_bindgen::prelude::*;

#[cfg_attr(feature = "js", wasm_bindgen)]
#[derive(Debug, Clone, Default)]
pub struct TransactionStrParams {
    secret_key: OnceCell<String>,
    timestamp: OnceCell<String>,
    ttl: OnceCell<String>,
    chain_name: OnceCell<String>,
    initiator_addr: OnceCell<String>,
    session_args_simple: OnceCell<ArgsSimple>,
    session_args_json: OnceCell<String>,
    pricing_mode: OnceCell<PricingMode>,
    additional_computation_factor: OnceCell<String>,
    payment_amount: OnceCell<String>,
    gas_price_tolerance: OnceCell<String>,
    receipt: OnceCell<String>,
    standard_payment: OnceCell<bool>,
    transferred_value: OnceCell<String>,
    session_entry_point: OnceCell<String>,
    chunked_args: OnceCell<Bytes>,
    min_bid_override: OnceCell<bool>,
}

const DEFAULT_PRICING_MODE: PricingMode = PricingMode::Classic;
pub const DEFAULT_TTL: &str = "30m";
pub const DEFAULT_GAS_PRICE: u64 = 1;
const DEFAULT_ADDITIONAL_COMPUTATION_FACTOR: u8 = 0;
const DEFAULT_STANDARD_PAYMENT: bool = true;

#[allow(clippy::too_many_arguments)]
#[cfg_attr(feature = "js", wasm_bindgen)]
impl TransactionStrParams {
    #[cfg_attr(feature = "js", wasm_bindgen(constructor))]
    pub fn new(
        chain_name: &str,
        initiator_addr: Option<String>,
        secret_key: Option<String>,
        timestamp: Option<String>,
        ttl: Option<String>,
        session_args_simple: Option<Vec<String>>,
        session_args_json: Option<String>,
        pricing_mode: Option<PricingMode>,
        additional_computation_factor: Option<String>,
        payment_amount: Option<String>,
        gas_price_tolerance: Option<String>,
        receipt: Option<String>,
        standard_payment: Option<bool>,
        transferred_value: Option<String>,
        session_entry_point: Option<String>,
        chunked_args: Option<Bytes>,
        min_bid_override: Option<bool>,
    ) -> Self {
        let mut transaction_params = TransactionStrParams::default();
        transaction_params.set_chain_name(chain_name);
        if let Some(initiator_addr) = initiator_addr {
            transaction_params.set_initiator_addr(&initiator_addr);
        }
        if let Some(secret_key) = secret_key {
            transaction_params.set_secret_key(&secret_key);
        };
        if timestamp.is_some() {
            transaction_params.set_timestamp(timestamp);
        }
        if ttl.is_some() {
            transaction_params.set_ttl(ttl);
        }
        if let Some(session_args_simple) = session_args_simple {
            transaction_params.set_session_args_simple(session_args_simple);
        }
        if let Some(session_args_json) = session_args_json {
            transaction_params.set_session_args_json(&session_args_json);
        }
        if let Some(pricing_mode) = pricing_mode {
            transaction_params.set_pricing_mode(pricing_mode);
        }
        if let Some(additional_computation_factor) = additional_computation_factor {
            transaction_params.set_additional_computation_factor(&additional_computation_factor);
        }
        if let Some(payment_amount) = payment_amount {
            transaction_params.set_payment_amount(&payment_amount);
        }
        if let Some(gas_price_tolerance) = gas_price_tolerance {
            transaction_params.set_gas_price_tolerance(&gas_price_tolerance);
        };
        if let Some(receipt) = receipt {
            transaction_params.set_receipt(&receipt);
        }
        if let Some(standard_payment) = standard_payment {
            transaction_params.set_standard_payment(standard_payment);
        }
        if let Some(transferred_value) = transferred_value {
            transaction_params.set_transferred_value(&transferred_value);
        }
        if let Some(session_entry_point) = session_entry_point {
            transaction_params.set_session_entry_point(&session_entry_point);
        }
        if let Some(chunked_args) = chunked_args {
            transaction_params.set_chunked_args(chunked_args);
        }
        if let Some(min_bid_override) = min_bid_override {
            transaction_params.set_min_bid_override(min_bid_override);
        }

        transaction_params
    }

    #[cfg_attr(feature = "js", wasm_bindgen)]
    pub fn new_with_defaults(
        chain_name: &str,
        initiator_addr: Option<String>,
        secret_key: Option<String>,
        ttl: Option<String>,
    ) -> Self {
        Self::new(
            chain_name,
            initiator_addr,
            secret_key,
            None, // timestamp
            ttl,
            None, // session_args_simple
            None, // session_args_json
            None, // pricing_mode
            None, // additional_computation_factor
            None, // payment_amount
            None, // gas_price_tolerance
            None, // receipt
            None, // standard_payment
            None, // transferred_value
            None, // session_entry_point
            None, // chunked_args
            None, // min_bid_override
        )
    }

    // Getter and setter for secret_key field
    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn secret_key(&self) -> Option<String> {
        self.secret_key.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_secret_key(&self, secret_key: &str) {
        self.secret_key.set(secret_key.to_string()).unwrap();
    }

    // Getter and setter for timestamp field
    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn timestamp(&self) -> Option<String> {
        self.timestamp.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_timestamp(&self, timestamp: Option<String>) {
        if let Some(mut timestamp) = timestamp {
            if timestamp.is_empty() {
                timestamp = get_current_timestamp(None);
            }
            self.timestamp.set(timestamp.to_string()).unwrap();
        } else {
            let timestamp = get_current_timestamp(timestamp);
            self.timestamp.set(timestamp).unwrap();
        };
    }

    #[cfg_attr(feature = "js", wasm_bindgen(js_name = "setDefaultTimestamp"))]
    pub fn set_default_timestamp(&self) {
        let current_timestamp = get_current_timestamp(None);
        self.timestamp.set(current_timestamp).unwrap();
    }

    // Getter and setter for ttl field
    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn ttl(&self) -> Option<String> {
        self.ttl.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_ttl(&self, ttl: Option<String>) {
        if let Some(mut ttl) = ttl {
            if ttl.is_empty() {
                ttl = get_ttl_or_default(None);
            }
            self.ttl.set(ttl.to_string()).unwrap();
        } else {
            let ttl = get_ttl_or_default(ttl.as_deref());
            self.ttl.set(ttl).unwrap();
        };
    }

    #[cfg_attr(feature = "js", wasm_bindgen(js_name = "setDefaultTTL"))]
    pub fn set_default_ttl(&self) {
        let ttl = get_ttl_or_default(None);
        self.ttl.set(ttl).unwrap();
    }

    // Getter and setter for chain_name field
    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn chain_name(&self) -> Option<String> {
        self.chain_name.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_chain_name(&self, chain_name: &str) {
        self.chain_name.set(chain_name.to_string()).unwrap();
    }

    // Getter and setter for initiator_addr field
    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn initiator_addr(&self) -> Option<String> {
        self.initiator_addr.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_initiator_addr(&self, initiator_addr: &str) {
        self.initiator_addr.set(initiator_addr.to_string()).unwrap();
    }

    // Getter and setter for session_args_simple field
    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn session_args_simple(&self) -> Option<ArgsSimple> {
        self.session_args_simple.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_session_args_simple(&mut self, session_args_simple: Vec<String>) {
        let args_simple = ArgsSimple::from(session_args_simple);
        self.session_args_simple.set(args_simple).unwrap();
    }

    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn session_args_json(&self) -> Option<String> {
        self.session_args_json.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_session_args_json(&self, session_args_json: &str) {
        self.session_args_json
            .set(session_args_json.to_string())
            .unwrap();
    }

    /// Typed session args. Parameter type is [`RuntimeArgs`]; string setters stay separate.
    pub fn set_session_args(&self, args: &RuntimeArgs) {
        let json = args
            .to_session_args_json_string()
            .expect("RuntimeArgs to session args JSON");
        self.set_session_args_json(&json);
    }

    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn pricing_mode(&self) -> Option<PricingMode> {
        self.pricing_mode.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_pricing_mode(&self, pricing_mode: PricingMode) {
        self.pricing_mode.set(pricing_mode).unwrap();
    }

    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn additional_computation_factor(&self) -> Option<String> {
        self.additional_computation_factor.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_additional_computation_factor(&self, additional_computation_factor: &str) {
        self.additional_computation_factor
            .set(additional_computation_factor.to_string())
            .unwrap();
    }

    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn payment_amount(&self) -> Option<String> {
        self.payment_amount.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_payment_amount(&self, payment_amount: &str) {
        self.payment_amount.set(payment_amount.to_string()).unwrap();
    }

    // Getter and setter for gas_price_tolerance field
    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn gas_price_tolerance(&self) -> Option<String> {
        self.gas_price_tolerance.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_gas_price_tolerance(&self, gas_price_tolerance: &str) {
        self.gas_price_tolerance
            .set(gas_price_tolerance.to_string())
            .unwrap();
    }

    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn receipt(&self) -> Option<String> {
        self.receipt.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_receipt(&self, receipt: &str) {
        self.receipt.set(receipt.to_string()).unwrap();
    }

    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn standard_payment(&self) -> Option<bool> {
        self.standard_payment.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_standard_payment(&self, standard_payment: bool) {
        self.standard_payment.set(standard_payment).unwrap();
    }

    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn transferred_value(&self) -> Option<String> {
        self.transferred_value.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_transferred_value(&self, transferred_value: &str) {
        self.transferred_value
            .set(transferred_value.to_string())
            .unwrap();
    }

    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn session_entry_point(&self) -> Option<String> {
        self.session_entry_point.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_session_entry_point(&self, session_entry_point: &str) {
        self.session_entry_point
            .set(session_entry_point.to_string())
            .unwrap();
    }

    #[cfg_attr(feature = "js", wasm_bindgen(getter))]
    pub fn chunked_args(&self) -> Option<Bytes> {
        self.chunked_args.get().cloned()
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_chunked_args(&self, chunked_args: Bytes) {
        self.chunked_args.set(chunked_args).unwrap();
    }

    #[cfg_attr(feature = "js", wasm_bindgen(setter))]
    pub fn set_min_bid_override(&self, min_bid_override: bool) {
        self.min_bid_override.set(min_bid_override).unwrap();
    }
}

// Convert TransactionStrParams to casper_client::cli::TransactionStrParams
pub fn transaction_str_params_to_casper_client(
    transaction_params: &TransactionStrParams,
) -> _TransactionStrParams<'_> {
    if transaction_params.timestamp.get().is_none() {
        transaction_params.set_default_timestamp();
    }
    if transaction_params.ttl.get().is_none() {
        transaction_params.set_default_ttl();
    }
    if transaction_params.pricing_mode.get().is_none() {
        transaction_params.set_pricing_mode(DEFAULT_PRICING_MODE);
    }
    if transaction_params.gas_price_tolerance.get().is_none() {
        transaction_params.set_gas_price_tolerance(&DEFAULT_GAS_PRICE.to_string());
    }

    if transaction_params.standard_payment.get().is_none() {
        transaction_params.set_standard_payment(DEFAULT_STANDARD_PAYMENT);
    }

    let session_args_simple: Vec<&str> = transaction_params
        .session_args_simple
        .get()
        .map_or_else(Vec::new, |args_simple| {
            args_simple.args().iter().map(String::as_str).collect()
        });

    let standard_payment_str = match transaction_params.standard_payment.get() {
        Some(true) => "true",
        _ => "false",
    };

    let pricing_mode = match transaction_params.pricing_mode.get() {
        Some(PricingMode::Classic) => PricingMode::CLASSIC,
        Some(PricingMode::Reserved) => PricingMode::RESERVED,
        _ => PricingMode::FIXED,
    };

    if transaction_params
        .additional_computation_factor
        .get()
        .is_none()
    {
        transaction_params
            .set_additional_computation_factor(&DEFAULT_ADDITIONAL_COMPUTATION_FACTOR.to_string());
    }

    _TransactionStrParams {
        chain_name: get_str_or_default(transaction_params.chain_name.get()),
        initiator_addr: get_str_or_default(transaction_params.initiator_addr.get()).to_string(),
        secret_key: get_str_or_default(transaction_params.secret_key.get()),
        timestamp: get_str_or_default(transaction_params.timestamp.get()),
        ttl: get_str_or_default(transaction_params.ttl.get()),
        session_args_simple,
        session_args_json: get_str_or_default(transaction_params.session_args_json.get()),
        pricing_mode,
        additional_computation_factor: get_str_or_default(
            transaction_params.additional_computation_factor.get(),
        ),
        payment_amount: get_str_or_default(transaction_params.payment_amount.get()),
        gas_price_tolerance: get_str_or_default(transaction_params.gas_price_tolerance.get()),
        receipt: get_str_or_default(transaction_params.receipt.get()),
        standard_payment: standard_payment_str,
        output_path: "",
        transferred_value: get_str_or_default(transaction_params.transferred_value.get()),
        session_entry_point: {
            let entry_point = get_str_or_default(transaction_params.session_entry_point.get());
            if entry_point.is_empty() {
                None
            } else {
                Some(entry_point)
            }
        },
        chunked_args: {
            let new_vec = || Vec::new();
            let chunked = transaction_params.chunked_args.get().map_or_else(
                new_vec,                // Default empty Vec if None
                |bytes| bytes.to_vec(), // Convert &cl::bytes::Bytes to Vec<u8>
            );
            if chunked.is_empty() {
                None // Return None if the Vec is empty
            } else {
                Some(chunked) // Return Some(Vec) if not empty
            }
        },
        min_bid_override: *(transaction_params.min_bid_override.get()).unwrap_or(&false),
    }
}

#[cfg(test)]
mod tests {
    use casper_types::{bytesrepr::ToBytes, Timestamp};

    use super::*;

    #[test]
    fn test_transaction_str_params_to_casper_client() {
        let secret_key = OnceCell::new();
        secret_key.set("secret_key".to_string()).unwrap();

        let timestamp = OnceCell::new();
        timestamp.set("1234567890".to_string()).unwrap();

        let ttl = OnceCell::new();
        ttl.set("30m".to_string()).unwrap();

        let chain_name = OnceCell::new();
        chain_name.set("test_chain".to_string()).unwrap();

        let initiator_addr = OnceCell::new();
        initiator_addr.set("account_id".to_string()).unwrap();

        let session_args_simple = OnceCell::new();
        let args = ArgsSimple::from(vec!["simple".to_string()]);
        session_args_simple.set(args).unwrap();

        let session_args_json = OnceCell::new();
        session_args_json.set("json".to_string()).unwrap();

        let pricing_mode = OnceCell::new();
        pricing_mode.set(PricingMode::Classic).unwrap();

        let additional_computation_factor = OnceCell::new();
        additional_computation_factor.set("0".to_string()).unwrap();

        let payment_amount = OnceCell::new();
        payment_amount.set("amount".to_string()).unwrap();

        let gas_price_tolerance = OnceCell::new();
        gas_price_tolerance.set("1".to_string()).unwrap();

        let receipt = OnceCell::new();
        receipt.set("receipt".to_string()).unwrap();

        let standard_payment = OnceCell::new();
        standard_payment.set(true).unwrap();

        let transferred_value = OnceCell::new();
        transferred_value.set("0".to_string()).unwrap();

        let session_entry_point = OnceCell::new();
        session_entry_point
            .set("session_entry_point".to_string())
            .unwrap();

        let chunked_args = OnceCell::new();
        chunked_args
            .set(Bytes::from("json".to_bytes().unwrap()))
            .unwrap();

        let min_bid_override = OnceCell::new();
        let _ = min_bid_override.set(true);

        let transaction_params = TransactionStrParams {
            secret_key,
            timestamp,
            ttl,
            chain_name,
            initiator_addr,
            session_args_simple,
            session_args_json,
            pricing_mode,
            additional_computation_factor,
            payment_amount,
            gas_price_tolerance,
            receipt,
            standard_payment,
            transferred_value,
            session_entry_point,
            chunked_args,
            min_bid_override,
        };

        let result = transaction_str_params_to_casper_client(&transaction_params);

        assert_eq!(result.secret_key, "secret_key");
        assert_eq!(result.timestamp, "1234567890");
        assert_eq!(result.ttl, "30m");
        assert_eq!(result.chain_name, "test_chain");
        assert_eq!(result.initiator_addr, "account_id");
        assert_eq!(result.session_args_simple, ["simple"]);
        assert_eq!(result.session_args_json, "json");
        assert_eq!(result.pricing_mode, "classic");
        assert_eq!(result.payment_amount, "amount");
        assert_eq!(result.gas_price_tolerance, "1");
        assert_eq!(result.additional_computation_factor, "0");
        assert_eq!(result.receipt, "receipt");
        assert_eq!(result.standard_payment, "true");
        assert_eq!(result.transferred_value, "0");
        assert_eq!(result.session_entry_point, Some("session_entry_point"));
        assert_eq!(
            result.chunked_args,
            Some(Bytes::from("json".to_bytes().unwrap()).to_vec())
        );
        assert_eq!(result.min_bid_override, true);
    }

    #[test]
    fn test_transaction_str_params_default_to_casper_client() {
        let mut transaction_params = TransactionStrParams::default();
        let timestamp = Timestamp::now().to_string();
        transaction_params.set_secret_key("secret_key");
        transaction_params.set_timestamp(Some(timestamp.clone()));

        transaction_params.set_ttl(Some("30m".to_string()));

        transaction_params.set_chain_name("test_chain");

        transaction_params.set_initiator_addr("account_id");

        let args = vec!["simple".to_string()];
        transaction_params.set_session_args_simple(args);

        transaction_params.set_session_args_json("json");
        transaction_params.set_gas_price_tolerance("1");
        transaction_params.set_pricing_mode(PricingMode::Fixed);
        transaction_params.set_additional_computation_factor("1");

        transaction_params.set_payment_amount("amount");

        transaction_params.set_receipt("receipt");

        transaction_params.set_standard_payment(true);

        let result = transaction_str_params_to_casper_client(&transaction_params);

        assert_eq!(result.secret_key, "secret_key");
        assert_eq!(result.timestamp, &timestamp);
        assert_eq!(result.ttl, "30m");
        assert_eq!(result.chain_name, "test_chain");
        assert_eq!(result.initiator_addr, "account_id");
        assert_eq!(result.session_args_simple, ["simple"]);
        assert_eq!(result.session_args_json, "json");
        assert_eq!(result.pricing_mode, "fixed");
        assert_eq!(result.payment_amount, "amount");
        assert_eq!(result.gas_price_tolerance, "1");
        assert_eq!(result.additional_computation_factor, "1");
        assert_eq!(result.receipt, "receipt");
        assert_eq!(result.standard_payment, "true");
        assert_eq!(result.transferred_value, "");
        assert_eq!(result.session_entry_point, None);
        assert_eq!(result.chunked_args, None);
        assert!(!result.min_bid_override);
    }

    #[test]
    fn test_set_session_args_from_runtime_args() {
        use crate::types::cl::cl_value::CLValue;

        let transaction_params = TransactionStrParams::default();
        let mut args = RuntimeArgs::new();
        args.insert_cl_value("message", CLValue::from_t("hi".to_string()).unwrap())
            .unwrap();
        args.insert_cl_value("count", CLValue::from_t(7u64).unwrap())
            .unwrap();
        transaction_params.set_session_args(&args);

        let json = transaction_params.session_args_json().unwrap();
        let parsed: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0]["name"], "message");
        assert!(parsed[0]["type"].get("ByteArray").is_some());

        let client = transaction_str_params_to_casper_client(&transaction_params);
        assert_eq!(client.session_args_json, json);
    }
}
