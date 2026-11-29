//! Complete-event publication across canonical packets and independent instruments.
//!
//! Root/group offsets and marker IDs 99/100 are explicit synthetic fixtures, not captured CME
//! deployment artifacts. Schema identity/version are pinned 1/13.

use of_adapters::{
    decode_cme_channel_310_template_46, BinaryByteOrder as Order, ByteCursor,
    CmeMdpBufferedError as BufferedError, CmeMdpChannel310BookProfile, CmeMdpFeed as Feed,
    CmeMdpMatchEventAdmission as Admission, CmeMdpMatchEventApplication as Application,
    CmeMdpMatchEventError as Error, CmeMdpMatchEventLimits as Limits,
    CmeMdpMatchEventPublisher as Owner, CmeMdpMatchEventTemplate as Template, CmeMdpMboBook,
    CmeMdpMbpEntryLayout, CmeMdpMbpIncremental, CmeMdpMbpIncrementalLayout,
    CmeMdpMbpRecoverySession as Session, SbeGroupCountWidth as Width, SbeGroupLimits, SbeMessage,
    SbeRepeatingGroup,
};

fn baseline(packet: u32, rpt: u32) -> [Session<4>; 2] {
    let mut first = Session::new(7, 2).unwrap();
    let mut second = Session::new(9, 2).unwrap();
    first.mark_live(packet, rpt, 1000).unwrap();
    second.mark_live(packet, rpt + 10, 1000).unwrap();
    [first, second]
}
fn baseline_with_implied(packet: u32, rpt: u32) -> [Session<4>; 2] {
    let mut first = Session::new(7, 2).unwrap();
    let mut second = Session::new(9, 2).unwrap();
    first.install_implied_snapshot(&[], &[]).unwrap();
    first.mark_live(packet, rpt, 1_000).unwrap();
    second.mark_live(packet, rpt + 10, 1_000).unwrap();
    [first, second]
}
fn limits() -> Limits {
    Limits::new(4096, 8192, 16, 8, 32, 4, 2, 100).unwrap()
}
fn bindings() -> [Template; 3] {
    [
        Template::new(46, 16, Some(8)).unwrap(),
        Template::new(99, 16, Some(8)).unwrap(),
        Template::new(100, 0, None).unwrap(),
    ]
}
fn owner_with(limits: Limits) -> Owner<4> {
    Owner::new(1, 10, &baseline(10, 10), &bindings(), limits).unwrap()
}
fn owner() -> Owner<4> {
    owner_with(limits())
}
fn frame(id: u16, root: u16, body: &[u8]) -> Vec<u8> {
    let mut bytes = u16::try_from(body.len() + 10)
        .unwrap()
        .to_le_bytes()
        .to_vec();
    for field in [root, id, 1, 13] {
        bytes.extend_from_slice(&field.to_le_bytes());
    }
    bytes.extend_from_slice(body);
    bytes
}
// (SecurityID, RptSeq, quantity, update action); all rows target first bid rank.
fn message(indicator: u8, time: u64, rows: &[(i32, u32, i32, u8)]) -> Vec<u8> {
    let mut body = time.to_le_bytes().to_vec();
    body.extend_from_slice(&[indicator, 0, 0, 0, 0, 0, 0, 0]);
    body.extend_from_slice(&[32, 0, u8::try_from(rows.len()).unwrap()]);
    for (id, rpt, qty, action) in rows {
        body.extend_from_slice(&100_i64.to_le_bytes());
        body.extend_from_slice(&qty.to_le_bytes());
        body.extend_from_slice(&id.to_le_bytes());
        body.extend_from_slice(&rpt.to_le_bytes());
        body.extend_from_slice(&1_i32.to_le_bytes());
        body.extend_from_slice(&[1, *action, b'0', 0, 0, 0, 0, 0]);
    }
    body.extend_from_slice(&[24, 0, 0]); // Validated empty following MBO group.
    frame(46, 16, &body)
}
fn marker(indicator: u8) -> Vec<u8> {
    let mut body = 1100_u64.to_le_bytes().to_vec();
    body.extend_from_slice(&[indicator, 0, 0, 0, 0, 0, 0, 0]);
    frame(99, 16, &body)
}
fn packet(sequence: u32, messages: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = sequence.to_le_bytes().to_vec();
    bytes.extend_from_slice(&1200_u64.to_le_bytes());
    for message in messages {
        bytes.extend_from_slice(message);
    }
    bytes
}
fn reject(reason: &'static str) -> Error {
    BufferedError::ProtocolRejected(reason).into()
}
fn decode(message: SbeMessage<'_>, app: &mut Application<'_, 4>) -> Result<(), Error> {
    match message.header().template_id() {
        46 => {
            let refresh = CmeMdpMbpIncremental::decode_with_count_width(
                message,
                CmeMdpChannel310BookProfile::new(),
                CmeMdpMbpIncrementalLayout::new(
                    16,
                    0,
                    8,
                    CmeMdpMbpEntryLayout::new(32, 0, 8, 12, 16, 20, 24, 25, 26),
                ),
                SbeGroupLimits::new(32, 1024).unwrap(),
                Width::U8,
            )
            .map_err(BufferedError::from)?;
            for entry in refresh.entries() {
                let entry = entry.map_err(BufferedError::from)?;
                app.observe_entry(entry, refresh.transact_time_ns())?;
            }
            let mut tail = ByteCursor::new(refresh.trailing_bytes());
            let mbo = SbeRepeatingGroup::decode_with_count_width(
                &mut tail,
                Order::LittleEndian,
                SbeGroupLimits::new(32, 1024).unwrap(),
                Width::U8,
            )?;
            if mbo.block_length() != 24 || !mbo.is_empty() || !tail.is_empty() {
                return Err(reject("unsupported or invalid following MBO group"));
            }
        }
        99 if message.body().len() == 16 => {}
        100 if message.body().is_empty() => {}
        _ => return Err(reject("unsupported synthetic message")),
    }
    Ok(())
}
fn quantity(sessions: &[Session<4>], index: usize) -> Option<u64> {
    sessions[index]
        .book()
        .bid(1)
        .unwrap()
        .map(|level| level.quantity)
}

// Schema-derived version-13 field offsets. This byte builder is a synthetic
// structural fixture, not a CME-captured wire message.
fn schema_13_template_46(mbo_action: u8) -> Vec<u8> {
    schema_13_template_46_with_type(mbo_action, b'0')
}

fn schema_13_template_46_with_type(mbo_action: u8, entry_type: u8) -> Vec<u8> {
    let mut body = 1300_u64.to_le_bytes().to_vec();
    body.extend_from_slice(&[0x80, 0, 0]);
    body.extend_from_slice(&[32, 0, 1]);
    body.extend_from_slice(&100_i64.to_le_bytes());
    body.extend_from_slice(&5_i32.to_le_bytes());
    body.extend_from_slice(&7_i32.to_le_bytes());
    body.extend_from_slice(&11_u32.to_le_bytes());
    body.extend_from_slice(&1_i32.to_le_bytes());
    body.extend_from_slice(&[1, 0, entry_type, 0, 0, 0, 0, 0]);
    body.extend_from_slice(&[24, 0, 0, 0, 0, 0, 0, 1]);
    body.extend_from_slice(&123_u64.to_le_bytes());
    body.extend_from_slice(&u64::MAX.to_le_bytes());
    body.extend_from_slice(&5_i32.to_le_bytes());
    body.extend_from_slice(&[u8::MAX, mbo_action, 0, 0]);
    frame(46, 11, &body)
}

fn decode_schema_13(
    message: SbeMessage<'_>,
    application: &mut Application<'_, 4>,
) -> Result<(), Error> {
    decode_cme_channel_310_template_46(message, application, SbeGroupLimits::new(32, 1024).unwrap())
}

fn swallow_schema_13_error(
    message: SbeMessage<'_>,
    application: &mut Application<'_, 4>,
) -> Result<(), Error> {
    let _ = decode_schema_13(message, application);
    Ok(())
}

#[test]
fn pinned_schema_decoder_accepts_aligned_mbo_group_and_publishes_mbp_event() {
    let mut owner = Owner::new(
        1,
        10,
        &baseline(10, 10),
        &[Template::new(46, 11, Some(8)).unwrap()],
        limits(),
    )
    .unwrap();
    let message = schema_13_template_46(2);
    let packet = packet(11, &[message]);
    assert_eq!(
        owner
            .on_packet_with(Feed::A, &packet, 1, decode_schema_13)
            .unwrap(),
        Admission::Accepted {
            completed: 1,
            pending: false
        }
    );
    assert_eq!(quantity(owner.published_sessions(), 0), Some(5));
    let evidence = owner.completed_event(0).unwrap().0;
    assert_eq!(evidence.updates, 1);
    assert_eq!(evidence.mbo_updates, 1);
}

#[test]
fn completed_event_retains_explicit_exchange_gateway_and_receive_times() {
    let template = Template::new(46, 16, Some(8))
        .unwrap()
        .with_exchange_time_offset(0)
        .unwrap();
    let mut owner = Owner::new(1, 10, &baseline(10, 10), &[template], limits()).unwrap();
    owner
        .on_packet_with_receive_time(
            Feed::A,
            &packet(11, &[message(0x80, 1100, &[(7, 11, 5, 0)])]),
            1000,
            1300,
            decode,
        )
        .unwrap();

    let evidence = owner.completed_event(0).unwrap().0;
    assert_eq!(evidence.exchange_time_ns, Some(1100));
    assert_eq!(evidence.gateway_time_ns, Some(1200));
    assert_eq!(evidence.receive_time_ns, Some(1300));
    assert_eq!(evidence.started_ns, 1000);
}

#[test]
fn pinned_schema_decoder_publishes_reference_linked_mbo_state_atomically() {
    let mut first_order = schema_13_template_46(0);
    let row = first_order.len() - 4;
    first_order[row] = 0; // ReferenceID resolves to the first MBP row.
    let initial_mbo = [CmeMdpMboBook::<128>::new(7), CmeMdpMboBook::new(9)];
    let mut owner = Owner::new_with_mbo_baseline(
        1,
        10,
        &baseline(10, 10),
        &initial_mbo,
        &[Template::new(46, 11, Some(8)).unwrap()],
        limits(),
    )
    .unwrap();
    let packet = packet(11, &[first_order]);

    assert_eq!(
        owner
            .on_packet_with(Feed::A, &packet, 1, decode_schema_13)
            .unwrap(),
        Admission::Accepted {
            completed: 1,
            pending: false
        }
    );
    let (evidence, books) = owner.completed_event_mbo(0).unwrap();
    assert_eq!(evidence.mbo_updates, 1);
    assert_eq!(books[0].len(), 1);
    assert_eq!(books[0].get_by_order_id(123).unwrap().price, 100);
    assert_eq!(
        books[0].get_by_order_id(123).unwrap().display_quantity,
        Some(5)
    );
    assert!(books[1].is_empty());
    assert_eq!(owner.published_mbo_books(), Some(books));
}

#[test]
fn pinned_schema_decoder_applies_implied_depth_separately_at_the_event_boundary() {
    let mut message = schema_13_template_46_with_type(2, b'E');
    let mbp_entry_offset = 10 + 11 + 8;
    message[mbp_entry_offset + 25] = 0; // New implied bid at level one.
    let mut owner = Owner::new(
        1,
        10,
        &baseline_with_implied(10, 10),
        &[Template::new(46, 11, Some(8)).unwrap()],
        limits(),
    )
    .unwrap();

    owner
        .on_packet_with(Feed::A, &packet(11, &[message]), 1, decode_schema_13)
        .unwrap();

    let (_, sessions) = owner.completed_event(0).unwrap();
    assert_eq!(sessions[0].book().bid(1).unwrap(), None);
    assert_eq!(
        sessions[0].implied_book().unwrap().bid(1).unwrap().unwrap(),
        of_adapters::CmeMdpMbpLevel::new(100, 5, 1)
    );
}

#[test]
fn implied_wire_rows_fail_closed_when_the_instrument_has_no_implied_baseline() {
    let mut message = schema_13_template_46_with_type(2, b'F');
    let mbp_entry_offset = 10 + 11 + 8;
    message[mbp_entry_offset + 25] = 0;
    let mut owner = Owner::new(
        1,
        10,
        &baseline(10, 10),
        &[Template::new(46, 11, Some(8)).unwrap()],
        limits(),
    )
    .unwrap();

    assert_eq!(
        owner.on_packet_with(Feed::A, &packet(11, &[message]), 1, decode_schema_13),
        Err(Error::Application(BufferedError::Session(
            of_adapters::CmeMdpMbpRecoverySessionError::ImpliedBookUninitialized
        )))
    );
    assert_eq!(owner.published_sessions()[0].book().bid(1).unwrap(), None);
    assert!(owner.is_failed());
}

#[test]
fn invalid_implied_quantity_preserves_the_published_two_level_book() {
    let initial = baseline_with_implied(10, 10);
    let before = *initial[0].implied_book().unwrap();
    let mut message = schema_13_template_46_with_type(2, b'F');
    let mbp_entry_offset = 10 + 11 + 8;
    message[mbp_entry_offset + 25] = 0;
    message[mbp_entry_offset + 8..mbp_entry_offset + 12].copy_from_slice(&(-1_i32).to_le_bytes());
    let mut owner = Owner::new(
        1,
        10,
        &initial,
        &[Template::new(46, 11, Some(8)).unwrap()],
        limits(),
    )
    .unwrap();

    assert!(owner
        .on_packet_with(Feed::A, &packet(11, &[message]), 1, decode_schema_13)
        .is_err());
    assert_eq!(
        *owner.published_sessions()[0].implied_book().unwrap(),
        before
    );
    assert!(owner.is_failed());
}

#[test]
fn invalid_mbo_update_keeps_the_previous_published_order_books() {
    let initial_mbo = [CmeMdpMboBook::<128>::new(7), CmeMdpMboBook::new(9)];
    let mut owner = Owner::new_with_mbo_baseline(
        1,
        10,
        &baseline(10, 10),
        &initial_mbo,
        &[Template::new(46, 11, Some(8)).unwrap()],
        limits(),
    )
    .unwrap();
    let before = owner.published_mbo_books().unwrap().to_vec();
    let mut invalid_reference = schema_13_template_46(0);
    let reference_offset = invalid_reference.len() - 4;
    invalid_reference[reference_offset] = 1;

    assert!(owner
        .on_packet_with(
            Feed::A,
            &packet(11, &[invalid_reference]),
            1,
            decode_schema_13,
        )
        .is_err());
    assert_eq!(owner.published_mbo_books().unwrap(), before);
    assert!(owner.completed_event_mbo(0).is_none());
    assert!(owner.is_failed());
}

#[test]
fn mbo_restart_requires_and_installs_the_matching_order_book_baseline() {
    let initial_mbo = [CmeMdpMboBook::<128>::new(7), CmeMdpMboBook::new(9)];
    let mut owner = Owner::new_with_mbo_baseline(
        1,
        10,
        &baseline(10, 10),
        &initial_mbo,
        &[Template::new(46, 11, Some(8)).unwrap()],
        limits(),
    )
    .unwrap();
    assert_eq!(
        owner.restart(2, 10, &baseline(10, 10)),
        Err(Error::InvalidConfiguration(
            "MBO baseline required for restart"
        ))
    );
    owner.invalidate();
    let mut recovered_order = CmeMdpMboBook::<128>::new(7);
    recovered_order
        .apply(of_adapters::CmeMdpMboUpdate {
            security_id: 7,
            order_id: 456,
            priority: Some(1),
            display_quantity: Some(3),
            side: of_adapters::CmeMdpMbpSide::Bid,
            price: 99,
            action: of_adapters::CmeMdpMboUpdateAction::New,
        })
        .unwrap();
    let recovered = [recovered_order, CmeMdpMboBook::new(9)];

    owner
        .restart_with_mbo_baseline(2, 11, &baseline(11, 11), &recovered)
        .unwrap();

    assert_eq!(owner.generation(), 2);
    assert_eq!(
        owner.published_mbo_books().unwrap()[0].get_by_order_id(456),
        recovered[0].get_by_order_id(456)
    );
    assert!(owner.is_ready());
}

#[test]
fn combined_mbp_and_mbo_rows_share_the_atomic_event_update_budget() {
    let limits = Limits::new(4096, 8192, 16, 8, 1, 4, 2, 100).unwrap();
    let mut owner = Owner::new(
        1,
        10,
        &baseline(10, 10),
        &[Template::new(46, 11, Some(8)).unwrap()],
        limits,
    )
    .unwrap();
    let published = owner.published_sessions().to_vec();
    let packet = packet(11, &[schema_13_template_46(2)]);

    assert!(matches!(
        owner.on_packet_with(Feed::A, &packet, 1, decode_schema_13),
        Err(Error::BudgetExceeded("event updates"))
    ));
    assert_eq!(owner.published_sessions(), published);
    assert!(owner.completed_event(0).is_none());
    assert!(!owner.is_ready());
}

#[test]
fn pinned_schema_decoder_rejects_invalid_mbo_action_atomically() {
    let mut owner = Owner::new(
        1,
        10,
        &baseline(10, 10),
        &[Template::new(46, 11, Some(8)).unwrap()],
        limits(),
    )
    .unwrap();
    let published = owner.published_sessions().to_vec();
    let packet = packet(11, &[schema_13_template_46(9)]);
    assert!(matches!(
        owner.on_packet_with(Feed::A, &packet, 1, decode_schema_13),
        Err(Error::UnsupportedMboAction(9))
    ));
    assert_eq!(owner.published_sessions(), published);
    assert!(owner.completed_event(0).is_none());
    assert!(!owner.is_ready());
}

#[test]
fn swallowed_concrete_decoder_error_cannot_publish_its_staged_mbp_row() {
    let mut owner = Owner::new(
        1,
        10,
        &baseline(10, 10),
        &[Template::new(46, 11, Some(8)).unwrap()],
        limits(),
    )
    .unwrap();
    let published = owner.published_sessions().to_vec();
    let packet = packet(11, &[schema_13_template_46(9)]);
    assert!(matches!(
        owner.on_packet_with(Feed::A, &packet, 1, swallow_schema_13_error),
        Err(Error::UnsupportedMboAction(9))
    ));
    assert_eq!(owner.published_sessions(), published);
    assert!(owner.completed_event(0).is_none());
    assert!(!owner.is_ready());
}

#[test]
fn cross_packet_multi_instrument_event_publishes_only_on_bit_seven() {
    let mut owner = owner();
    let initial = owner.published_sessions().to_vec();
    let first = packet(11, &[message(4, 1100, &[(7, 11, 5, 0)])]);
    assert_eq!(
        owner.on_packet_with(Feed::A, &first, 1, decode).unwrap(),
        Admission::Accepted {
            completed: 0,
            pending: true
        }
    );
    assert_eq!(owner.published_sessions(), initial);
    assert!(!owner.is_ready());
    assert!(owner.completed_event(0).is_none());
    assert_eq!(
        owner.on_packet_with(Feed::B, &first, 2, decode).unwrap(),
        Admission::Duplicate
    );
    let second = packet(12, &[message(0, 1200, &[(9, 21, 8, 0)]), marker(0x80)]);
    assert_eq!(
        owner.on_packet_with(Feed::B, &second, 3, decode).unwrap(),
        Admission::Accepted {
            completed: 1,
            pending: false
        }
    );
    let (event, books) = owner.completed_event(0).unwrap();
    assert_eq!(
        (
            event.first_packet,
            event.last_packet,
            event.messages,
            event.updates,
            event.packets,
            event.sources
        ),
        (11, 12, 3, 2, 2, 3)
    );
    assert_eq!(quantity(books, 0), Some(5));
    assert_eq!(quantity(books, 1), Some(8));
    assert!(owner.is_ready());
    assert_eq!(owner.published_sessions(), books);
    assert_eq!(owner.published_packet_sequence(), 12);
}

#[test]
fn every_completed_event_is_preserved_before_a_later_open_event_in_the_same_packet() {
    let mut owner = owner();
    let bytes = packet(
        11,
        &[
            message(0x80, 1100, &[(7, 11, 5, 0)]),
            message(0x80, 1101, &[(7, 12, 6, 1)]),
            message(4, 1102, &[(7, 13, 7, 1)]),
        ],
    );
    assert_eq!(
        owner.on_packet_with(Feed::A, &bytes, 1, decode).unwrap(),
        Admission::Accepted {
            completed: 2,
            pending: true
        }
    );
    assert_eq!(quantity(owner.completed_event(0).unwrap().1, 0), Some(5));
    assert_eq!(quantity(owner.completed_event(1).unwrap().1, 0), Some(6));
    assert_eq!(quantity(owner.published_sessions(), 0), Some(6));
    assert!(!owner.is_ready());
    let incomplete_anchor = owner.published_sessions().to_vec();
    assert_eq!(
        owner.restart(2, 11, &incomplete_anchor),
        Err(Error::StaleRestart)
    );
    assert!(owner.has_pending_event());
    owner
        .on_packet_with(Feed::A, &packet(12, &[marker(0x80)]), 2, decode)
        .unwrap();
    assert_eq!(quantity(owner.published_sessions(), 0), Some(7));
    assert_eq!(owner.completed_event(0).unwrap().0.first_packet, 11);
    assert!(owner.is_ready());
}

#[test]
fn late_semantic_failure_revokes_all_completed_prefixes_of_the_packet() {
    for suffix in [
        message(0x80, 1101, &[(9, 21, -1, 0)]),
        message(0x80, 1101, &[(9, 22, 8, 0)]),
        frame(101, 0, &[]),
    ] {
        let mut owner = owner();
        owner
            .on_packet_with(
                Feed::A,
                &packet(11, &[message(0x80, 1100, &[(7, 11, 4, 0)])]),
                1,
                decode,
            )
            .unwrap();
        let before = owner.published_sessions().to_vec();
        let bytes = packet(12, &[message(0x80, 1101, &[(7, 12, 5, 1)]), suffix]);
        assert!(owner.on_packet_with(Feed::A, &bytes, 2, decode).is_err());
        assert_eq!(owner.published_sessions(), before);
        assert_eq!(owner.published_packet_sequence(), 11);
        assert!(owner.completed_event(0).is_none());
        assert!(owner.is_failed());
        assert!(!owner.is_ready());
    }
}

#[test]
fn malformed_following_group_cannot_close_a_cross_packet_event() {
    let mut owner = owner();
    owner
        .on_packet_with(
            Feed::A,
            &packet(11, &[message(4, 1100, &[(7, 11, 5, 0)])]),
            1,
            decode,
        )
        .unwrap();
    let before = owner.published_sessions().to_vec();
    let mut final_message = message(0x80, 1101, &[(9, 21, 8, 0)]);
    *final_message.last_mut().unwrap() = 1; // Nonempty MBO group with no entry bytes.
    assert!(owner
        .on_packet_with(Feed::B, &packet(12, &[final_message]), 2, decode)
        .is_err());
    assert_eq!(owner.published_sessions(), before);
    assert!(owner.completed_event(0).is_none());
}

#[test]
fn swallowed_row_errors_and_callback_panics_cannot_leave_publication_enabled() {
    let mut owner = owner();
    let before = owner.published_sessions().to_vec();
    let bytes = packet(11, &[message(0x80, 1100, &[(7, 12, 5, 0)])]);
    assert!(owner
        .on_packet_with(Feed::A, &bytes, 1, |message, app| {
            let _ = decode(message, app);
            Ok(())
        })
        .is_err());
    assert_eq!(owner.published_sessions(), before);
    let mut owner = self::owner();
    let good = packet(11, &[message(0x80, 1100, &[(7, 11, 5, 0)])]);
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = owner.on_packet_with(Feed::A, &good, 1, |message, app| {
            decode(message, app)?;
            panic!("injected decoder panic");
        });
    }));
    assert!(panic.is_err());
    assert!(owner.is_failed());
    assert_eq!(owner.published_sessions(), before);
    assert!(owner.completed_event(0).is_none());
}

#[test]
fn gap_closes_the_open_event_and_restart_cannot_erase_observed_boundaries() {
    let mut owner = owner();
    let before = owner.published_sessions().to_vec();
    owner
        .on_packet_with(
            Feed::A,
            &packet(11, &[message(4, 1100, &[(7, 11, 5, 0)])]),
            1,
            decode,
        )
        .unwrap();
    assert_eq!(
        owner.on_packet_with(Feed::B, &packet(13, &[marker(0x80)]), 2, decode),
        Err(Error::ChannelGap)
    );
    assert_eq!(owner.published_sessions(), before);
    assert!(owner.restart(1, 13, &baseline(13, 13)).is_err());
    assert!(owner.restart(2, 12, &baseline(12, 12)).is_err());
    assert!(owner.is_failed());
    owner.restart(2, 13, &baseline(13, 13)).unwrap();
    assert!(owner.is_ready());
    owner
        .on_packet_with(
            Feed::A,
            &packet(14, &[message(0x80, 1400, &[(7, 14, 9, 0)])]),
            3,
            decode,
        )
        .unwrap();
    assert_eq!(quantity(owner.published_sessions(), 0), Some(9));
    assert_eq!(quantity(owner.published_sessions(), 1), None);
    assert_eq!(owner.generation(), 2);
}

#[test]
fn timeout_is_not_extended_by_duplicate_or_heartbeat_traffic() {
    let mut owner = owner();
    let first = packet(11, &[message(4, 1100, &[(7, 11, 5, 0)])]);
    owner.on_packet_with(Feed::A, &first, 10, decode).unwrap();
    owner.on_packet_with(Feed::B, &first, 50, decode).unwrap();
    owner
        .on_packet_with(Feed::A, &packet(12, &[frame(100, 0, &[])]), 100, decode)
        .unwrap();
    assert!(!owner.is_ready());
    assert_eq!(owner.check_deadline(110), Err(Error::Timeout));
    assert_eq!(quantity(owner.published_sessions(), 0), None);
    assert!(owner.is_failed());
}

#[test]
fn each_event_and_packet_output_budget_fails_closed_at_its_boundary() {
    let cases = [
        (
            Limits::new(40, 8192, 16, 8, 32, 4, 2, 100).unwrap(),
            "packet bytes",
        ),
        (
            Limits::new(4096, 25, 16, 8, 32, 4, 2, 100).unwrap(),
            "event bytes",
        ),
        (
            Limits::new(4096, 8192, 1, 8, 32, 4, 2, 100).unwrap(),
            "event messages",
        ),
        (
            Limits::new(4096, 8192, 16, 8, 1, 4, 2, 100).unwrap(),
            "event updates",
        ),
        (
            Limits::new(4096, 8192, 16, 8, 32, 1, 2, 100).unwrap(),
            "packet events",
        ),
    ];
    for (limits, reason) in cases {
        let mut owner = owner_with(limits);
        let before = owner.published_sessions().to_vec();
        let bytes = if reason == "packet events" {
            packet(11, &[message(0x80, 1100, &[(7, 11, 5, 0)]), marker(0x80)])
        } else {
            packet(
                11,
                &[
                    message(4, 1100, &[(7, 11, 5, 0), (9, 21, 8, 0)]),
                    marker(0x80),
                ],
            )
        };
        assert_eq!(
            owner.on_packet_with(Feed::A, &bytes, 1, decode),
            Err(Error::BudgetExceeded(reason))
        );
        assert_eq!(owner.published_sessions(), before);
        assert!(owner.is_failed());
        assert!(owner.completed_event(0).is_none());
    }
    let mut owner = owner_with(Limits::new(4096, 8192, 16, 1, 32, 4, 2, 100).unwrap());
    owner
        .on_packet_with(
            Feed::A,
            &packet(11, &[message(4, 1100, &[(7, 11, 5, 0)])]),
            1,
            decode,
        )
        .unwrap();
    assert_eq!(
        owner.on_packet_with(Feed::A, &packet(12, &[frame(100, 0, &[])]), 2, decode),
        Err(Error::BudgetExceeded("event packets"))
    );
}

#[test]
fn schema_drift_resend_reserved_bits_conflicting_copies_and_clock_regression_close_readiness() {
    for indicator in [0x20, 0x40, 0xa0] {
        let mut owner = owner();
        assert_eq!(
            owner.on_packet_with(Feed::A, &packet(11, &[marker(indicator)]), 1, decode),
            Err(Error::UnsupportedIndicator(indicator))
        );
        assert!(owner.is_failed());
    }
    for offset in [6, 8] {
        // SchemaID/version inside a canonical frame.
        let mut owner = owner();
        let mut bad = marker(0x80);
        bad[offset] = 2;
        assert_eq!(
            owner.on_packet_with(Feed::A, &packet(11, &[bad]), 1, decode),
            Err(Error::UnsupportedHeader)
        );
    }
    let mut owner = owner();
    let first = packet(11, &[message(4, 1100, &[(7, 11, 5, 0)])]);
    owner.on_packet_with(Feed::A, &first, 1, decode).unwrap();
    let conflict = packet(11, &[message(4, 1100, &[(7, 11, 6, 0)])]);
    assert_eq!(
        owner.on_packet_with(Feed::B, &conflict, 2, decode),
        Err(Error::ConflictingCopy)
    );
    let mut owner = self::owner();
    owner.on_packet_with(Feed::A, &first, 10, decode).unwrap();
    assert_eq!(owner.check_deadline(9), Err(Error::ClockRegression));
}

#[test]
fn wrap_and_invalid_restart_preserve_published_books() {
    let mut owner =
        Owner::new(1, u32::MAX, &baseline(u32::MAX, 10), &bindings(), limits()).unwrap();
    let before = owner.published_sessions().to_vec();
    assert_eq!(
        owner.on_packet_with(Feed::A, &packet(0, &[marker(0x80)]), 1, decode),
        Err(Error::ChannelGap)
    );
    assert_eq!(owner.published_sessions(), before);
    let mut wrong = baseline(u32::MAX, 10);
    wrong[0] = Session::new(8, 2).unwrap();
    wrong[0].mark_live(u32::MAX, 10, 1000).unwrap();
    assert!(owner.restart(2, u32::MAX, &wrong).is_err());
    assert_eq!(owner.published_sessions(), before);
    assert!(owner.is_failed());
}

#[test]
fn quiet_instruments_keep_rptseq_time_and_can_join_later_events() {
    let mut owner = owner();
    owner
        .on_packet_with(
            Feed::A,
            &packet(11, &[message(0x80, 1100, &[(7, 11, 5, 0)])]),
            1,
            decode,
        )
        .unwrap();
    let quiet = owner.published_sessions()[1];
    assert_eq!(quiet.recovery().last_channel_sequence(), Some(11));
    assert_eq!(quiet.recovery().last_rpt_seq(), Some(20));
    assert_eq!(quiet.recovery().last_transact_time_ns(), Some(1000));
    owner
        .on_packet_with(
            Feed::B,
            &packet(12, &[message(0x80, 1200, &[(9, 21, 8, 0)])]),
            2,
            decode,
        )
        .unwrap();
    assert_eq!(quantity(owner.published_sessions(), 0), Some(5));
    assert_eq!(quantity(owner.published_sessions(), 1), Some(8));
}

#[test]
fn invalid_configuration_fails_before_any_publication_owner_exists() {
    assert!(Template::new(46, 8, Some(8)).is_err());
    assert!(Template::new(46, 16, Some(8))
        .unwrap()
        .with_exchange_time_offset(9)
        .is_err());
    assert!(Limits::new(1, 1, 1, 1, 1, 1, 1, 0).is_err());
    let duplicate = [bindings()[0], bindings()[0]];
    assert!(Owner::new(1, 10, &baseline(10, 10), &duplicate, limits()).is_err());
    let single = [baseline(10, 10)[0]; 2];
    assert!(Owner::new(1, 10, &single, &bindings(), limits()).is_err());
}

#[test]
fn packet_partitioning_and_redundant_copies_preserve_complete_event_books() {
    let messages = [
        message(0, 1100, &[(7, 11, 5, 0)]),
        message(4, 1101, &[(9, 21, 8, 0)]),
        message(0, 1102, &[(7, 12, 6, 1)]),
        marker(0x80),
    ];
    for mask in 0..8 {
        let mut owner = owner();
        let mut sequence = 11;
        let mut start = 0;
        for end in 1..=messages.len() {
            if end != messages.len() && mask & (1 << (end - 1)) == 0 {
                continue;
            }
            let bytes = packet(sequence, &messages[start..end]);
            owner
                .on_packet_with(Feed::A, &bytes, u64::from(sequence), decode)
                .unwrap();
            if end != messages.len() {
                assert!(owner.completed_event(0).is_none());
                assert_eq!(quantity(owner.published_sessions(), 0), None);
            }
            owner
                .on_packet_with(Feed::B, &bytes, u64::from(sequence), decode)
                .unwrap();
            start = end;
            sequence += 1;
        }
        assert!(owner.is_ready());
        assert_eq!(quantity(owner.published_sessions(), 0), Some(6));
        assert_eq!(quantity(owner.published_sessions(), 1), Some(8));
        assert_eq!(
            owner.published_sessions()[0].recovery().last_rpt_seq(),
            Some(12)
        );
        assert_eq!(
            owner.published_sessions()[1].recovery().last_rpt_seq(),
            Some(21)
        );
    }
}

#[test]
fn truncated_datagrams_never_invoke_the_semantic_decoder_or_publish_a_prefix() {
    let first = message(0x80, 1100, &[(7, 11, 5, 0)]);
    let bytes = packet(11, &[first.clone(), message(0x80, 1101, &[(9, 21, 8, 0)])]);
    for length in 0..bytes.len() {
        if length == 12 + first.len() {
            continue;
        } // A valid shorter datagram.
        let mut owner = owner();
        let before = owner.published_sessions().to_vec();
        let mut calls = 0;
        assert!(
            owner
                .on_packet_with(Feed::A, &bytes[..length], 1, |message, app| {
                    calls += 1;
                    decode(message, app)
                })
                .is_err(),
            "accepted truncated datagram of length {length}"
        );
        assert_eq!(calls, 0);
        assert_eq!(owner.published_sessions(), before);
        assert!(owner.completed_event(0).is_none());
        assert!(owner.is_failed());
    }
}

#[test]
fn externally_detected_reset_revokes_output_until_a_new_baseline() {
    let mut owner = owner();
    owner
        .on_packet_with(
            Feed::A,
            &packet(11, &[message(0x80, 1100, &[(7, 11, 5, 0)])]),
            1,
            decode,
        )
        .unwrap();
    let before = owner.published_sessions().to_vec();
    assert!(owner.completed_event(0).is_some());
    owner.invalidate();
    assert!(!owner.is_ready());
    assert!(owner.completed_event(0).is_none());
    assert_eq!(owner.published_sessions(), before);
    assert_eq!(
        owner.on_packet_with(Feed::A, &packet(12, &[marker(0x80)]), 2, decode),
        Err(Error::Failed)
    );
    owner.restart(2, 11, &baseline(11, 11)).unwrap();
    assert!(owner.is_ready());
}

#[test]
fn malformed_message_headers_cannot_be_forgotten_by_restart() {
    let mut owner = owner();
    let mut bad = packet(15, &[marker(0x80)]);
    bad[14..16].copy_from_slice(&u16::MAX.to_le_bytes());
    assert!(owner.on_packet_with(Feed::A, &bad, 1, decode).is_err());
    assert_eq!(
        owner.restart(2, 14, &baseline(14, 14)),
        Err(Error::StaleRestart)
    );
    owner.restart(2, 15, &baseline(15, 15)).unwrap();
    assert!(owner.is_ready());
}

#[test]
fn duplicate_instrument_rows_and_rows_in_non_event_templates_poison_the_message() {
    let mut owner = owner();
    let duplicate = message(0x80, 1100, &[(7, 11, 5, 0), (7, 11, 6, 1)]);
    assert!(owner
        .on_packet_with(Feed::A, &packet(11, &[duplicate]), 1, decode)
        .is_err());
    assert_eq!(quantity(owner.published_sessions(), 0), None);
    let mut owner = self::owner();
    let mut disguised = message(0x80, 1100, &[(7, 11, 5, 0)]);
    disguised[4..6].copy_from_slice(&100_u16.to_le_bytes());
    assert!(owner
        .on_packet_with(Feed::A, &packet(11, &[disguised]), 1, |message, app| {
            // Attempt to apply rows from a template registered as outside events.
            let body = message.body();
            let encoded = frame(46, 16, body);
            let synthetic = SbeMessage::decode(&encoded[2..], Order::LittleEndian)?;
            let _ = decode(synthetic, app);
            Ok(())
        })
        .is_err());
    assert!(owner.is_failed());
    assert_eq!(quantity(owner.published_sessions(), 0), None);
}
