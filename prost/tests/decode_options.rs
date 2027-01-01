#![cfg(all(feature = "derive", not(feature = "no-recursion-limit")))]

use prost::{DecodeOptions, Message};

#[derive(Clone, PartialEq, Message)]
struct Tree {
    #[prost(message, optional, boxed, tag = "1")]
    child: Option<Box<Tree>>,
    #[prost(uint32, tag = "2")]
    leaf: u32,
}

/// Returns the encoding of `depth` nested trees, built without recursion.
fn nested(depth: usize) -> Vec<u8> {
    // The length of each level, from the innermost one outwards.
    let mut lengths = vec![2usize]; // the leaf field: key and varint 7
    for _ in 0..depth {
        let inner = *lengths.last().unwrap();
        lengths.push(1 + prost::length_delimiter_len(inner) + inner);
    }
    let mut buf = Vec::with_capacity(*lengths.last().unwrap());
    for &inner in lengths[..depth].iter().rev() {
        buf.push(0x0a); // field 1, length delimited
        prost::encode_length_delimiter(inner, &mut buf).unwrap();
    }
    buf.extend_from_slice(&[0x10, 7]);
    buf
}

#[test]
fn default_options_match_decode() {
    assert!(Tree::decode(&nested(100)[..]).is_ok());
    assert!(Tree::decode_with_options(&nested(100)[..], DecodeOptions::default()).is_ok());

    let error = Tree::decode(&nested(101)[..]).unwrap_err();
    assert!(error.is_depth_limit());
    assert_eq!(
        Tree::decode_with_options(&nested(101)[..], DecodeOptions::new()).unwrap_err(),
        error
    );
}

#[test]
fn recursion_limit_is_honored() {
    let options = DecodeOptions::new().recursion_limit(300);
    let tree = Tree::decode_with_options(&nested(300)[..], options).unwrap();
    assert_eq!(tree.encode_to_vec(), nested(300));
    assert!(Tree::decode_with_options(&nested(301)[..], options)
        .unwrap_err()
        .is_depth_limit());

    let options = DecodeOptions::new().recursion_limit(10);
    assert!(Tree::decode_with_options(&nested(10)[..], options).is_ok());
    assert!(Tree::decode_with_options(&nested(11)[..], options)
        .unwrap_err()
        .is_depth_limit());
}

#[test]
fn merge_with_options_keeps_existing_fields() {
    let mut tree = Tree {
        child: None,
        leaf: 1,
    };
    let options = DecodeOptions::new().recursion_limit(150);
    tree.merge_with_options(&nested(120)[..], options).unwrap();
    assert_eq!(tree.leaf, 1);
    assert!(tree.child.is_some());

    let mut tree = Tree::default();
    assert!(tree
        .merge_with_options(&nested(151)[..], options)
        .unwrap_err()
        .is_depth_limit());
}

#[test]
fn malformed_input_is_not_a_depth_error() {
    let error = Tree::decode(&[0x0a, 0x05][..]).unwrap_err();
    assert!(!error.is_depth_limit());
}

#[test]
fn length_delimited_decode_honors_options() {
    let bytes = nested(150);
    let mut buf = Vec::new();
    prost::encode_length_delimiter(bytes.len(), &mut buf).unwrap();
    buf.extend_from_slice(&bytes);
    assert!(Tree::decode_length_delimited(&buf[..])
        .unwrap_err()
        .is_depth_limit());
    // The outer message counts as a level too, as in `decode_length_delimited`.
    let options = DecodeOptions::new().recursion_limit(151);
    let tree = Tree::decode_length_delimited_with_options(&buf[..], options).unwrap();
    assert_eq!(tree.encode_to_vec(), bytes);

    let mut merged = Tree::default();
    let options = DecodeOptions::new().recursion_limit(150);
    assert!(merged
        .merge_length_delimited_with_options(&buf[..], options)
        .unwrap_err()
        .is_depth_limit());
}
