use std::collections::HashMap;

use clar2wasm::compile;
use clar2wasm::datastore::{BurnDatastore, StacksConstants};
use clar2wasm::initialize::initialize_contract;
use clar2wasm::tools::execute;
use clar2wasm::wasm_utils::call_function;
use clarity::consts::CHAIN_ID_TESTNET;
use clarity::types::StacksEpochId;
use clarity::util::hash::hex_bytes;
use clarity::vm::contexts::{CallStack, GlobalContext};
use clarity::vm::contracts::Contract;
use clarity::vm::costs::LimitedCostTracker;
use clarity::vm::database::{ClarityDatabase, MemoryBackingStore};
use clarity::vm::errors::{CheckErrors, Error};
use clarity::vm::types::{
    PrincipalData, QualifiedContractIdentifier, ResponseData, StandardPrincipalData,
};
use clarity::vm::{ClarityVersion, ContractContext, Value};

#[macro_use]
mod lib_tests;

test_multi_contract_call_response!(
    test_boom_nft_mint_series,
    ["boom-nft-compact"],
    "boom-nft-compact",
    "mint-series",
    &[
        Value::Principal(
            PrincipalData::parse("SP3ZKEEAH65V6P0PEY91QHFKSQEP8RJXDPQSN9WZS").unwrap()
        ),
        Value::none(),
        Value::string_utf8_from_string_utf8_literal("Boom!".to_owned()).unwrap(),
        Value::cons_list_unsanitized(vec![Value::Tuple(
            clarity::vm::types::TupleData::from_data(vec![
                (
                    "name".into(),
                    Value::string_utf8_from_string_utf8_literal("name".to_owned()).unwrap()
                ),
                ("number".into(), Value::UInt(1)),
                (
                    "uri".into(),
                    Value::string_ascii_from_bytes("https://boom-nft-41369b66-36da-4442-be60-fff6d755b065.s3.amazonaws.com/dd085ed2-fdcd-4404-b436-9222aaf90595.png".bytes().collect()).unwrap()
                ),
                (
                    "mime-type".into(),
                    Value::string_ascii_from_bytes("png".bytes().collect()).unwrap()
                ),
                (
                    "hash".into(),
                    Value::buff_from(
                        hex_bytes(
                            "5c679b38f932bf3a578935c639114f1999b59494906534feca765ab68f0e5748"
                        )
                        .unwrap()
                    )
                    .unwrap()
                ),
            ])
            .unwrap()
        )])
        .unwrap(),
    ],
    |response: ResponseData| {
        assert!(response.committed);
        println!("response: {:?}", response);
    }
);

test_multi_contract_call_response!(
    test_boom_nft_mint_series_fail,
    ["boom-nft-compact"],
    "boom-nft-compact",
    "mint-series-fail",
    &[
        Value::Principal(
            PrincipalData::parse("SP3ZKEEAH65V6P0PEY91QHFKSQEP8RJXDPQSN9WZS").unwrap()
        ),
        Value::none(),
        Value::string_utf8_from_string_utf8_literal("Boom!".to_owned()).unwrap(),
        Value::cons_list_unsanitized(vec![Value::Tuple(
            clarity::vm::types::TupleData::from_data(vec![
                (
                    "name".into(),
                    Value::string_utf8_from_string_utf8_literal("name".to_owned()).unwrap()
                ),
                ("number".into(), Value::UInt(1)),
                (
                    "uri".into(),
                    Value::string_ascii_from_bytes("https://boom-nft-41369b66-36da-4442-be60-fff6d755b065.s3.amazonaws.com/dd085ed2-fdcd-4404-b436-9222aaf90595.png".bytes().collect()).unwrap()
                ),
                (
                    "mime-type".into(),
                    Value::string_ascii_from_bytes("png".bytes().collect()).unwrap()
                ),
                (
                    "hash".into(),
                    Value::buff_from(
                        hex_bytes(
                            "5c679b38f932bf3a578935c639114f1999b59494906534feca765ab68f0e5748"
                        )
                        .unwrap()
                    )
                    .unwrap()
                ),
            ])
            .unwrap()
        )])
        .unwrap(),
    ],
    |response: ResponseData| {
        assert!(response.committed);
        println!("response: {:?}", response);
    }
);

test_multi_contract_call_response!(
    test_boom_nft_mint,
    ["boom-nft-compact"],
    "boom-nft-compact",
    "mint-boom-wrapper",
    &[
        Value::Tuple(
            clarity::vm::types::TupleData::from_data(vec![
                (
                    "name".into(),
                    Value::string_utf8_from_string_utf8_literal("name".to_owned()).unwrap()
                ),
                ("number".into(), Value::UInt(1)),
                (
                    "uri".into(),
                    Value::string_ascii_from_bytes("https://boom-nft-41369b66-36da-4442-be60-fff6d755b065.s3.amazonaws.com/dd085ed2-fdcd-4404-b436-9222aaf90595.png".bytes().collect()).unwrap()
                ),
                (
                    "mime-type".into(),
                    Value::string_ascii_from_bytes("png".bytes().collect()).unwrap()
                ),
                (
                    "hash".into(),
                    Value::buff_from(
                        hex_bytes(
                            "5c679b38f932bf3a578935c639114f1999b59494906534feca765ab68f0e5748"
                        )
                        .unwrap()
                    )
                    .unwrap()
                ),
            ])
            .unwrap()
        ),
        Value::Tuple(
            clarity::vm::types::TupleData::from_data(vec![
                (
                    "creator".into(),
                    Value::Principal(
                        PrincipalData::parse("SP3ZKEEAH65V6P0PEY91QHFKSQEP8RJXDPQSN9WZS").unwrap()
                    )
                ),
                ("creator-name".into(), Value::none()),
                (
                    "series-name".into(),
                    Value::string_utf8_from_string_utf8_literal("Boom!".to_owned()).unwrap()
                ),
                ("count".into(), Value::UInt(0)),
                ("ids".into(), Value::cons_list_unsanitized(vec![Value::UInt(0)]).unwrap()),
            ])
            .unwrap()
        ),
    ],
    |response: ResponseData| {
        assert!(response.committed);
        println!("response: {:?}", response);
    }
);
