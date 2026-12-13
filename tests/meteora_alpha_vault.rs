//! Synthetic instruction-wire regressions; no execution result is inferred.
use sol_shred_sdk::{
    core::events::DexEvent, instr::program_ids::METEORA_ALPHA_VAULT_PROGRAM_ID,
    parse_transaction_dex_events_with_filter, parse_transaction_dex_events_with_loaded_addresses,
    signature::Signature, transaction::VersionedTransaction, EventType, EventTypeFilter, Pubkey,
};
use solana_message::{
    compiled_instruction::CompiledInstruction, v0, Message, MessageHeader, VersionedMessage,
};

fn fixture() -> VersionedTransaction {
    let mut keys = vec![
        Pubkey::new_from_array([1; 32]),
        METEORA_ALPHA_VAULT_PROGRAM_ID,
    ];
    keys.extend((2..10).map(|v| Pubkey::new_from_array([v; 32])));
    keys.push(Pubkey::default());
    keys.push(
        "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
            .parse()
            .unwrap(),
    );
    let mut data = vec![242, 35, 198, 137, 82, 225, 242, 182];
    data.extend(u64::MAX.to_le_bytes());
    let mut transfer = 2u32.to_le_bytes().to_vec();
    transfer.extend(1000u64.to_le_bytes());
    let instructions = vec![
        CompiledInstruction {
            program_id_index: 10,
            accounts: vec![0, 5],
            data: transfer,
        },
        CompiledInstruction {
            program_id_index: 11,
            accounts: vec![5],
            data: vec![17],
        },
        CompiledInstruction {
            program_id_index: 1,
            accounts: vec![2, 3, 4, 5, 6, 7, 11, 0, 9, 1],
            data,
        },
    ];
    VersionedTransaction {
        signatures: vec![Signature::default()],
        message: VersionedMessage::Legacy(Message {
            header: MessageHeader {
                num_required_signatures: 1,
                num_readonly_signed_accounts: 0,
                num_readonly_unsigned_accounts: 0,
            },
            account_keys: keys,
            recent_blockhash: Default::default(),
            instructions,
        }),
    }
}
fn parse(tx: &VersionedTransaction, filter: Option<&EventTypeFilter>) -> Vec<DexEvent> {
    let mut events = vec![];
    parse_transaction_dex_events_with_filter(
        tx,
        Signature::default(),
        42,
        7,
        123,
        filter,
        &mut events,
    );
    events
}
#[test]
fn deposit_request_preserves_accounts_and_budget_without_counting_wrap() {
    let mut tx = fixture();
    let filter =
        EventTypeFilter::include_only(vec![EventType::MeteoraAlphaVaultDepositInstruction]);
    for selected in [None, Some(&filter)] {
        let events = parse(&tx, selected);
        assert_eq!(events.len(), 1);
        let DexEvent::MeteoraAlphaVaultDepositInstruction(e) = &events[0] else {
            panic!("deposit request")
        };
        let k = tx.message.static_account_keys();
        assert_eq!(
            [
                e.vault,
                e.pool,
                e.escrow,
                e.source_token,
                e.token_vault,
                e.token_mint,
                e.token_program,
                e.owner,
                e.event_authority,
                e.program
            ],
            [k[2], k[3], k[4], k[5], k[6], k[7], k[11], k[0], k[9], k[1]]
        );
        assert_eq!(e.max_amount, u64::MAX);
        assert_eq!(
            (
                e.metadata.slot,
                e.metadata.tx_index,
                e.metadata.grpc_recv_us
            ),
            (42, 7, 123)
        );
    }
    assert!(parse(
        &tx,
        Some(&EventTypeFilter::include_only(vec![
            EventType::PumpFunTrade
        ]))
    )
    .is_empty());
    if let VersionedMessage::Legacy(m) = &mut tx.message {
        m.instructions.push(m.instructions[2].clone());
    }
    assert_eq!(parse(&tx, Some(&filter)).len(), 2);
    if let VersionedMessage::Legacy(m) = &mut tx.message {
        m.instructions.truncate(2);
    }
    assert!(parse(&tx, None).is_empty());
}
#[test]
fn rejects_unrelated_or_malformed_instructions() {
    for case in 0..6 {
        let mut tx = fixture();
        let VersionedMessage::Legacy(m) = &mut tx.message else {
            unreachable!()
        };
        match case {
            0 => m.account_keys[1] = Pubkey::new_from_array([99; 32]),
            1 => {
                m.instructions[2].data.pop();
            }
            2 => m.instructions[2].data[0] ^= 1,
            3 => {
                m.instructions[2].accounts.pop();
            }
            4 => m.instructions[2].accounts[9] = 10,
            _ => m.instructions[2].data.push(0),
        }
        assert!(parse(&tx, None).is_empty(), "case {case}");
    }
}
#[test]
fn alt_accounts_require_resolution_including_loaded_program() {
    for static_count in [1, 2] {
        let tx = fixture();
        let VersionedMessage::Legacy(m) = tx.message else {
            unreachable!()
        };
        let loaded = m.account_keys[static_count..].to_vec();
        let tx = VersionedTransaction {
            signatures: tx.signatures,
            message: VersionedMessage::V0(v0::Message {
                header: m.header,
                account_keys: m.account_keys[..static_count].to_vec(),
                recent_blockhash: m.recent_blockhash,
                instructions: m.instructions,
                address_table_lookups: vec![v0::MessageAddressTableLookup {
                    account_key: Pubkey::new_from_array([50; 32]),
                    writable_indexes: (0..loaded.len() as u8).collect(),
                    readonly_indexes: vec![],
                }],
            }),
        };
        assert!(parse(&tx, None).is_empty());
        let filter =
            EventTypeFilter::include_only(vec![EventType::MeteoraAlphaVaultDepositInstruction]);
        let mut provisional = vec![];
        sol_shred_sdk::parse_transaction_dex_events_best_effort(
            &tx,
            Signature::default(),
            42,
            7,
            123,
            Some(&filter),
            &mut provisional,
        );
        assert!(provisional.is_empty());
        let mut events = vec![];
        parse_transaction_dex_events_with_loaded_addresses(
            &tx,
            &loaded,
            &[],
            Signature::default(),
            42,
            7,
            123,
            None,
            &mut events,
        )
        .unwrap();
        assert_eq!(events.len(), 1);
        assert!(parse_transaction_dex_events_with_loaded_addresses(
            &tx,
            &loaded[1..],
            &[],
            Signature::default(),
            42,
            7,
            123,
            None,
            &mut vec![]
        )
        .is_err());
    }
}
