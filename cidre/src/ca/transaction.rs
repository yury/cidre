use crate::{arc, define_obj_type, ns, objc};

define_obj_type!(
   #[doc(alias = "CATransaction")]
   pub Transaction(ns::Id),
   sym CATransaction
);

impl Transaction {
    #[objc::msg_send(begin)]
    pub fn begin();

    #[objc::msg_send(commit)]
    pub fn commit();

    #[objc::msg_send(flush)]
    pub fn flush();

    #[objc::msg_send(lock)]
    pub fn lock();

    #[objc::msg_send(unlock)]
    pub fn unlock();

    #[objc::msg_send(disableActions)]
    pub fn disable_actions() -> bool;

    #[objc::msg_send(setDisableActions:)]
    pub fn set_disable_actions(val: bool);

    /// Called on the main thread once every animation added after this in the transaction is
    /// done or removed; at once, on commit, when there is none.
    #[cfg(feature = "blocks")]
    #[objc::msg_send(setCompletionBlock:)]
    pub fn set_completion_block(val: Option<&mut crate::blocks::CompletionBlock>);

    #[inline]
    pub fn perform<R, F: FnMut() -> R>(mut f: F) -> R {
        Self::begin();
        let r = f();
        Self::commit();
        r
    }

    #[inline]
    pub fn perform_with_disabled_actions<R, F: FnMut() -> R>(mut f: F) -> R {
        Self::perform(|| {
            Self::set_disable_actions(true);
            f()
        })
    }
}
