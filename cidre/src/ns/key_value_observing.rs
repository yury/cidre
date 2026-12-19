use std::{cell::RefCell, ffi::c_void};

use crate::{arc, define_obj_type, define_opts, ns, objc};

define_opts!(
    #[doc(alias = "NSKeyValueObservingOptions")]
    pub KvoOpts(usize)
);
impl KvoOpts {
    pub const NEW: Self = Self(0x01);
    pub const OLD: Self = Self(0x02);
    pub const INITIAL: Self = Self(0x04);
    pub const PRIOR: Self = Self(0x08);
}

#[doc(alias = "NSKeyValueChange")]
#[derive(Debug, Eq, PartialEq, Copy, Clone)]
#[repr(usize)]
pub enum KvChange {
    Setting = 1,
    Insertion = 2,
    Removal = 3,
    Replacement = 4,
}

#[doc(alias = "NSKeyValueSetMutationKind")]
#[derive(Debug, Eq, PartialEq, Copy, Clone)]
#[repr(usize)]
pub enum KvSetMutationKind {
    Union = 1,
    Minus = 2,
    Intersect = 3,
    Set = 4,
}

define_obj_type!(
    #[doc(alias = "NSKeyValueChangeKey")]
    pub KvChangeKey(ns::String)
);
impl KvChangeKey {
    pub fn kind() -> &'static Self {
        unsafe { NSKeyValueChangeKindKey }
    }

    pub fn new() -> &'static Self {
        unsafe { NSKeyValueChangeNewKey }
    }

    pub fn old() -> &'static Self {
        unsafe { NSKeyValueChangeOldKey }
    }

    pub fn indexes() -> &'static Self {
        unsafe { NSKeyValueChangeIndexesKey }
    }

    pub fn is_prior_key() -> &'static Self {
        unsafe { NSKeyValueChangeNotificationIsPriorKey }
    }
}

pub trait KvObserving {
    #[objc::msg_send(observeValueForKeyPath:ofObject:change:context:)]
    fn observe_value_for_key_path(
        &mut self,
        key_path: Option<&ns::String>,
        of_object: Option<&ns::Id>,
        change: Option<&ns::Dictionary<KvChangeKey, ns::Id>>,
        context: *mut c_void,
    );
}

pub struct Observer<F>
where
    F: FnMut(Option<&ns::String>, Option<&ns::Id>, Option<&ns::Dictionary<KvChangeKey, ns::Id>>),
{
    cidre_observer: arc::R<CidreObserver>,
    _closure: Box<RefCell<F>>,
}

impl<F> std::fmt::Debug for Observer<F>
where
    F: FnMut(Option<&ns::String>, Option<&ns::Id>, Option<&ns::Dictionary<KvChangeKey, ns::Id>>),
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Observer")
            .field("cidre_observer", &self.cidre_observer)
            .finish()
    }
}

impl<F> Observer<F>
where
    F: FnMut(Option<&ns::String>, Option<&ns::Id>, Option<&ns::Dictionary<KvChangeKey, ns::Id>>),
{
    unsafe fn change_handler(
        context: *mut c_void,
        key_path: Option<&ns::String>,
        object: Option<&ns::Id>,
        change: Option<&ns::Dictionary<KvChangeKey, ns::Id>>,
    ) {
        // The boxed closure stays at this address until Drop unregisters it.
        let closure = unsafe { &*context.cast::<RefCell<F>>() };
        closure.borrow_mut()(key_path, object, change)
    }

    pub fn with_obj<'ar, O: objc::Obj>(
        obj: &mut O,
        key_path: &ns::String,
        options: KvoOpts,
        closure: F,
    ) -> Result<Box<Self>, &'ar ns::Exception>
    where
        O: objc::Obj + KvObserverRegistration,
    {
        // The context must survive moves of Observer and INITIAL may fire
        // synchronously inside add_observer.
        let closure = Box::new(RefCell::new(closure));
        let context = std::ptr::from_ref(closure.as_ref()).cast_mut().cast();
        let o = CidreObserver::with(ObserverState {
            obj: arc::Weak::from_obj(obj.as_id_ref()),
            key_path: key_path.retained(),
            context,
            change: Self::change_handler,
        });
        obj.add_observer(&o, key_path, options, context)?;
        Ok(Box::new(Self {
            cidre_observer: o,
            _closure: closure,
        }))
    }
}

impl<F> Drop for Observer<F>
where
    F: FnMut(Option<&ns::String>, Option<&ns::Id>, Option<&ns::Dictionary<KvChangeKey, ns::Id>>),
{
    fn drop(&mut self) {
        self.cidre_observer.invalide()
    }
}

#[objc::protocol(CidreKVObserverRegistration)]
pub trait KvObserverRegistration {
    #[objc::msg_send(addObserver:forKeyPath:options:context:)]
    unsafe fn add_observer_throws(
        &mut self,
        observer: &ns::Id,
        for_key_path: &ns::String,
        options: KvoOpts,
        context: *mut c_void,
    );

    #[objc::msg_send(removeObserver:forKeyPath:context:)]
    unsafe fn remove_observer_ctx_throws(
        &mut self,
        observer: &ns::Id,
        key_path: &ns::String,
        context: *mut c_void,
    );

    #[objc::msg_send(removeObserver:forKeyPath:)]
    unsafe fn remove_observer_throws(&mut self, observer: &ns::Id, key_path: &ns::String);

    fn add_observer<'ear>(
        &mut self,
        observer: &ns::Id,
        for_key_path: &ns::String,
        options: KvoOpts,
        context: *mut c_void,
    ) -> ns::ExResult<'ear> {
        ns::try_catch(|| unsafe {
            self.add_observer_throws(observer, for_key_path, options, context)
        })
    }

    fn remove_observer_ctx<'ear>(
        &mut self,
        observer: &ns::Id,
        for_key_path: &ns::String,
        context: *mut c_void,
    ) -> ns::ExResult<'ear> {
        ns::try_catch(|| unsafe {
            self.remove_observer_ctx_throws(observer, for_key_path, context)
        })
    }

    fn remove_observer<'ear>(
        &mut self,
        observer: &ns::Id,
        for_key_path: &ns::String,
    ) -> ns::ExResult<'ear> {
        ns::try_catch(|| unsafe { self.remove_observer_throws(observer, for_key_path) })
    }
}

pub struct ObserverState {
    obj: arc::Weak<ns::Id>,
    key_path: arc::R<ns::String>,
    context: *mut c_void,
    change: unsafe fn(
        *mut c_void,
        Option<&ns::String>,
        Option<&ns::Id>,
        Option<&ns::Dictionary<KvChangeKey, ns::Id>>,
    ),
}

// Keep the Rust payload distinct from the ivars of older CidreObserver classes.
define_obj_type!(pub CidreObserver, ObserverState, CIDRE_KVO_OBSERVER);

#[objc::add_methods]
impl CidreObserver {
    #[objc::overrides(observeValueForKeyPath:ofObject:change:context:)]
    fn observe_value(
        &self,
        key_path: Option<&ns::String>,
        object: Option<&ns::Id>,
        change: Option<&ns::Dictionary<KvChangeKey, ns::Id>>,
        context: *mut c_void,
    ) {
        let state = self.inner();
        if state.context == context {
            unsafe { (state.change)(context, key_path, object, change) }
        }
    }

    #[objc::overrides(invalidate)]
    fn invalidate(&self) {
        let state = self.inner();
        if let Some(mut obj) = state.obj.upgrade() {
            unsafe { obj.remove_observer_ctx_throws(self, &state.key_path, state.context) }
        }
    }
}

impl KvObserverRegistration for ns::Id {}

impl CidreObserver {
    pub fn invalide(&self) {
        self.invalidate()
    }
}

unsafe extern "C" {
    static NSKeyValueChangeKindKey: &'static KvChangeKey;
    static NSKeyValueChangeNewKey: &'static KvChangeKey;
    static NSKeyValueChangeOldKey: &'static KvChangeKey;
    static NSKeyValueChangeIndexesKey: &'static KvChangeKey;
    static NSKeyValueChangeNotificationIsPriorKey: &'static KvChangeKey;
}

#[cfg(test)]
mod tests {
    use crate::ns;

    static mut CALLS_COUNT: usize = 0;

    #[test]
    fn basics() {
        let mut q = ns::OpQueue::new();

        let _observer = ns::Observer::with_obj(
            q.as_mut(),
            ns::str!(c"name"),
            ns::KvoOpts::NEW,
            |_key, _obj, _change| unsafe {
                CALLS_COUNT += 1;
            },
        )
        .unwrap();

        q.set_name(Some(ns::str!(c"nice")));

        let mut pi = ns::ProcessInfo::current();

        let _observer = ns::Observer::with_obj(
            &mut *pi,
            ns::str!(c"thermalState"),
            ns::KvoOpts::INITIAL,
            |_key, _obj, _change| unsafe {
                CALLS_COUNT += 1;
            },
        )
        .unwrap();

        assert_eq!(unsafe { CALLS_COUNT }, 2);
    }

    #[test]
    fn callbacks_follow_registration_when_observers_move() {
        let hits = [std::cell::Cell::new(0), std::cell::Cell::new(0)];
        let register = |queue: &mut ns::OpQueue, index: usize| {
            let hits = &hits;
            ns::Observer::with_obj(
                queue,
                ns::str!(c"name"),
                ns::KvoOpts::NEW,
                move |_, _, _| {
                    hits[index].set(hits[index].get() + 1);
                },
            )
            .unwrap()
        };
        let mut a = ns::OpQueue::new();
        let mut b = ns::OpQueue::new();
        let mut first = register(&mut a, 0);
        let mut second = register(&mut b, 1);
        std::mem::swap(&mut *first, &mut *second);
        a.set_name(Some(ns::str!(c"first")));
        assert_eq!(hits[0].get(), 1);
        assert_eq!(hits[1].get(), 0);
    }

    #[test]
    fn unregisters_on_drop() {
        let mut q = ns::OpQueue::new();
        let mut calls = 0;
        let observer = ns::Observer::with_obj(
            &mut *q,
            ns::str!(c"name"),
            ns::KvoOpts::INITIAL,
            |key, object, _| {
                assert_eq!(key, Some(ns::str!(c"name")));
                assert!(object.is_some());
                calls += 1;
            },
        )
        .unwrap();
        q.set_name(Some(ns::str!(c"observed")));
        drop(observer);
        q.set_name(Some(ns::str!(c"unobserved")));
        assert_eq!(calls, 2);
    }

    #[test]
    fn observed_object_can_drop_first() {
        let mut q = ns::OpQueue::new();
        let weak = crate::arc::Weak::from_retained(&q);
        let observer =
            ns::Observer::with_obj(&mut *q, ns::str!(c"name"), ns::KvoOpts::NEW, |_, _, _| {})
                .unwrap();
        drop(q);
        assert!(weak.upgrade().is_none());
        drop(observer);
    }

    #[test]
    fn fail() {
        let mut q = ns::OpQueue::new();
        let _observer = ns::Observer::with_obj(
            q.as_mut(),
            ns::str!(c"wrong. name"),
            ns::KvoOpts::NEW,
            |_key, _obj, _change| {},
        )
        .expect_err("should fail");
    }
}
