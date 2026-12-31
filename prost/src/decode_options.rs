//! Options for a single decode call.

/// Options for a single decode call.
///
/// Pass them to [`Message::decode_with_options`] or
/// [`Message::merge_with_options`]. The default options decode exactly as
/// [`Message::decode`] does: at most 100 nested messages.
///
/// With the `no-recursion-limit` feature, the limits in these options are
/// ignored.
///
/// [`Message::decode`]: crate::Message::decode
/// [`Message::decode_with_options`]: crate::Message::decode_with_options
/// [`Message::merge_with_options`]: crate::Message::merge_with_options
///
/// # Example
///
/// ```
/// # #[cfg(all(feature = "derive", not(feature = "no-recursion-limit")))]
/// # fn main() {
/// use prost::{DecodeOptions, Message};
///
/// #[derive(Clone, PartialEq, Message)]
/// struct Tree {
///     #[prost(message, optional, boxed, tag = "1")]
///     child: Option<Box<Tree>>,
/// }
///
/// let mut tree = Tree::default();
/// for _ in 0..150 {
///     tree = Tree { child: Some(Box::new(tree)) };
/// }
/// let bytes = tree.encode_to_vec();
///
/// // 150 levels are more than the default limit of 100.
/// assert!(Tree::decode(&bytes[..]).unwrap_err().is_depth_limit());
///
/// let options = DecodeOptions::new().recursion_limit(200);
/// assert_eq!(Tree::decode_with_options(&bytes[..], options).unwrap(), tree);
/// # }
/// # #[cfg(not(all(feature = "derive", not(feature = "no-recursion-limit"))))]
/// # fn main() {}
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodeOptions {
    pub(crate) recursion_limit: u32,
}

impl DecodeOptions {
    /// Returns the default options: a recursion limit of 100.
    pub const fn new() -> DecodeOptions {
        DecodeOptions {
            recursion_limit: crate::RECURSION_LIMIT,
        }
    }

    /// Sets how many messages may nest below the message that is decoded.
    ///
    /// Each nested message uses stack space, so a limit far above the default
    /// can overflow the stack of the thread on deeply nested input.
    pub const fn recursion_limit(mut self, limit: u32) -> DecodeOptions {
        self.recursion_limit = limit;
        self
    }
}

impl Default for DecodeOptions {
    fn default() -> DecodeOptions {
        DecodeOptions::new()
    }
}
