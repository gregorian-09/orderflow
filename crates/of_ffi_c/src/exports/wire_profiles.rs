//! Allocated JSON discovery for exact wire profiles, independent of engine handles.
//!
//! It contains the implementation helpers for this module responsibility. The file is grouped under
//! `crates/of_ffi_c/src/exports` beside `analytics`, `execution`; the enclosing directory separates
//! this responsibility from adjacent module concerns.

use super::{allocate_json_string, cstr_to_string, of_error_t};
use std::ffi::c_char;

/// Allocates schema-version-1 inventory JSON for all exact wire profiles.
///
/// Includes feature-disabled entries, build availability, specifications,
/// supported messages, evidence and explicit limitations. This query does not
/// create an engine, connect a transport or change legacy provider inventory.
/// On success, free `*out_json` with [`crate::of_string_free`]; `*out_len` excludes
/// the trailing NUL byte. Errors leave both output slots unchanged.
///
/// # Pointer contract
/// Output slots must be writable, aligned and nonoverlapping when non-null.
/// Null output slots return `OF_ERR_INVALID_ARG` without publishing an allocation.
#[no_mangle]
pub extern "C" fn of_get_wire_profile_inventory_json(
    out_json: *mut *const c_char,
    out_len: *mut u32,
) -> i32 {
    if out_json.is_null() || out_len.is_null() {
        return of_error_t::OF_ERR_INVALID_ARG as i32;
    }
    allocate_json_string(of_runtime::wire_profile_inventory_json(), out_json, out_len)
}

/// Allocates schema-version-1 exact-ID lookup JSON, with `profile: null` if unknown.
///
/// Known feature-disabled entries return a descriptor with `compiled: false`.
/// No trimming or case folding occurs. Null, empty or non-UTF-8 IDs return
/// `OF_ERR_INVALID_ARG`. Errors leave output slots unchanged. On success,
/// `*out_len` excludes the NUL terminator; release `*out_json` using
/// [`crate::of_string_free`], including for unknown-ID envelopes.
///
/// # Pointer contract
/// `profile_id` must point to a readable NUL-terminated string when non-null.
/// Non-null output slots must be writable, aligned and nonoverlapping.
#[no_mangle]
pub extern "C" fn of_get_wire_profile_json(
    profile_id: *const c_char,
    out_json: *mut *const c_char,
    out_len: *mut u32,
) -> i32 {
    if out_json.is_null() || out_len.is_null() {
        return of_error_t::OF_ERR_INVALID_ARG as i32;
    }
    let Some(profile_id) = cstr_to_string(profile_id).filter(|id| !id.is_empty()) else {
        return of_error_t::OF_ERR_INVALID_ARG as i32;
    };
    allocate_json_string(
        of_runtime::wire_profile_json(&profile_id),
        out_json,
        out_len,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        ffi::{CStr, CString},
        ptr,
    };

    fn take_json(pointer: *const c_char, length: u32) -> serde_json::Value {
        assert!(!pointer.is_null());
        // SAFETY: Successful calls return a live NUL-terminated owned string.
        let bytes = unsafe { CStr::from_ptr(pointer) }.to_bytes();
        assert_eq!(bytes.len(), length as usize);
        let value = serde_json::from_slice(bytes).unwrap();
        crate::of_string_free(pointer);
        value
    }

    #[test]
    fn discovery_allocations_match_registry_without_needing_an_engine() {
        let mut output = ptr::null();
        let mut length = 0;
        assert_eq!(
            of_get_wire_profile_inventory_json(&mut output, &mut length),
            0
        );
        let inventory = take_json(output, length);
        assert_eq!(
            inventory,
            serde_json::from_str::<serde_json::Value>(&of_runtime::wire_profile_inventory_json())
                .unwrap()
        );
        for profile in of_adapters::adapter_protocol_profile_descriptors() {
            let id = CString::new(profile.profile_id).unwrap();
            for _ in 0..2 {
                output = ptr::null();
                length = 0;
                assert_eq!(
                    of_get_wire_profile_json(id.as_ptr(), &mut output, &mut length),
                    0
                );
                let lookup = take_json(output, length);
                assert_eq!(lookup["profile"]["compiled"], profile.compiled);
                assert_eq!(lookup["profile"]["quality"], "experimental");
                assert!(inventory["profiles"]
                    .as_array()
                    .unwrap()
                    .contains(&lookup["profile"]));
            }
        }
        let unknown = CString::new("unknown-profile").unwrap();
        assert_eq!(
            of_get_wire_profile_json(unknown.as_ptr(), &mut output, &mut length),
            0
        );
        assert!(take_json(output, length)["profile"].is_null());
    }

    #[test]
    fn invalid_arguments_leave_existing_output_slots_unchanged() {
        let sentinel = CString::new("unchanged").unwrap();
        let mut output = sentinel.as_ptr();
        let mut length = 123;
        let valid = CString::new("cme-mdp3-channel310-mbp-template46").unwrap();
        let empty = CString::new("").unwrap();
        let invalid_utf8 = CString::new(vec![0xff]).unwrap();
        for id in [ptr::null(), empty.as_ptr(), invalid_utf8.as_ptr()] {
            assert_eq!(of_get_wire_profile_json(id, &mut output, &mut length), 1);
            assert_eq!(output, sentinel.as_ptr());
            assert_eq!(length, 123);
        }
        for (json, len) in [
            (ptr::null_mut(), &mut length as *mut u32),
            (&mut output as *mut *const c_char, ptr::null_mut()),
        ] {
            assert_eq!(of_get_wire_profile_inventory_json(json, len), 1);
            assert_eq!(of_get_wire_profile_json(valid.as_ptr(), json, len), 1);
            assert_eq!(output, sentinel.as_ptr());
            assert_eq!(length, 123);
        }
    }
}
