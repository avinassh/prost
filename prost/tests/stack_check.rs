// These tests also run with the `no-recursion-limit` feature, which must not
// turn off the stack check.
#![cfg(all(feature = "stack-check", feature = "derive"))]

use prost::{DecodeOptions, Message};

#[derive(Clone, PartialEq, Message)]
struct Tree {
    #[prost(message, optional, boxed, tag = "1")]
    child: Option<Box<Tree>>,
}

/// Returns the encoding of `depth` nested trees, built without recursion.
fn nested(depth: usize) -> Vec<u8> {
    let mut lengths = vec![0usize];
    for _ in 0..depth {
        let inner = *lengths.last().unwrap();
        lengths.push(1 + prost::length_delimiter_len(inner) + inner);
    }
    let mut buf = Vec::with_capacity(*lengths.last().unwrap());
    for &inner in lengths[..depth].iter().rev() {
        buf.push(0x0a); // field 1, length delimited
        prost::encode_length_delimiter(inner, &mut buf).unwrap();
    }
    buf
}

#[test]
fn stack_check_stops_a_deep_decode_on_a_small_thread() {
    // Without the stack check, this input overflows a 256 KiB stack.
    let bytes = nested(200_000);
    let options = DecodeOptions::new()
        .recursion_limit(u32::MAX)
        .stack_reserve(64 * 1024);
    let error = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(move || Tree::decode_with_options(&bytes[..], options).unwrap_err())
        .unwrap()
        .join()
        .unwrap();
    assert!(error.is_depth_limit());
    assert!(error.to_string().ends_with("stack depth limit exceeded"));
}

#[test]
fn stack_check_accepts_input_that_fits() {
    let options = DecodeOptions::new()
        .recursion_limit(1_000)
        .stack_reserve(64 * 1024);
    let tree = std::thread::Builder::new()
        .stack_size(8 * 1024 * 1024)
        .spawn(move || Tree::decode_with_options(&nested(500)[..], options).unwrap())
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(tree.encode_to_vec(), nested(500));
}
