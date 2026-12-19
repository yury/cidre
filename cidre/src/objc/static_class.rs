//! Experimental 64-bit Mach-O class definitions for `define_obj_type!`.
//!
//! The Objective-C runtime owns and mutates these records. Only form raw
//! addresses here. The superclass and metaclass relocations come from the
//! same binding as `super_cls()`, including for another static Rust class.

use std::ffi::c_void;

#[repr(C)]
pub struct ClassRecord {
    isa: *const c_void,
    superclass: *const c_void,
    cache: *const u8,
    vtable: usize,
    data: *const u8,
}

impl ClassRecord {
    pub const fn new(isa: *const c_void, superclass: *const c_void, data: *const u8) -> Self {
        unsafe extern "C" {
            static _objc_empty_cache: u8;
        }
        Self {
            isa,
            superclass,
            cache: &raw const _objc_empty_cache,
            vtable: 0,
            data,
        }
    }
}

/// Only strong bindings and other static classes provide this pair.
#[doc(hidden)]
#[macro_export]
macro_rules! objc_class_symbols {
    ($name:ident) => {
        #[doc(hidden)]
        pub const __CIDRE_CLASS_PAIR: (*const std::ffi::c_void, *const std::ffi::c_void) = {
            unsafe extern "C" {
                #[link_name = concat!("OBJC_CLASS_$_", stringify!($name))]
                static CLASS: u8;
                #[link_name = concat!("OBJC_METACLASS_$_", stringify!($name))]
                static META: u8;
            }
            ((&raw const CLASS).cast(), (&raw const META).cast())
        };
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! objc_static_class {
    ($ty:ident, $base:path, $name:ident, $size:expr) => {
        const _: () = {
            mod metadata {
                use super::*;
                #[cfg(not(target_pointer_width = "64"))]
                compile_error!("static Objective-C classes require the 64-bit Apple ABI");

                use $crate::objc::static_class::ClassRecord;
                const _: () = assert!(std::mem::size_of::<ClassRecord>() == 40);
                const IVAR_SIZE: usize = $size;
                const _: () = assert!(8 + IVAR_SIZE <= u32::MAX as usize);
                const SUPER: (*const std::ffi::c_void, *const std::ffi::c_void) =
                    <$base>::__CIDRE_CLASS_PAIR;

                unsafe extern "C" {
                    #[link_name = concat!("CIDRE_RO_", stringify!($name))]
                    static RO: u8;
                    #[link_name = concat!("CIDRE_META_RO_", stringify!($name))]
                    static META_RO: u8;
                }

                #[unsafe(export_name = concat!("OBJC_METACLASS_$_", stringify!($name)))]
                #[unsafe(link_section = "__DATA,__objc_data")]
                static mut META: ClassRecord = ClassRecord::new(
                    $crate::objc::Id::__CIDRE_CLASS_PAIR.1,
                    SUPER.1,
                    &raw const META_RO,
                );

                #[unsafe(export_name = concat!("OBJC_CLASS_$_", stringify!($name)))]
                #[unsafe(link_section = "__DATA,__objc_data")]
                static mut CLASS: ClassRecord = ClassRecord::new(
                    (&raw const META).cast(),
                    SUPER.0,
                    &raw const RO,
                );

                // The class already exists and has been realized by libobjc.
                // Reuse Cidre's method builders for protocol implementations,
                // overrides and payload lifetime hooks.
                extern "C" fn load(
                    cls: &$crate::objc::Class<$crate::objc::Id>,
                    _: &$crate::objc::Sel,
                ) {
                    $ty::cidre_install_methods(cls);
                }

                // Match clang's objc2 class_ro_t, absolute method and ivar lists.
                // Start at sizeof(NSObject). The non-fragile ABI slides the ivar
                // and adjusts the instance size when the superclass is larger.
                // Keep the method list in its own linker atom (non-L label).
                // Apple's linker may rewrite the list to relative entries.
                core::arch::global_asm!(
                    concat!(
                        ".section __TEXT,__objc_classname,cstring_literals\n",
                        "Lname_", stringify!($name), ": .asciz \"", stringify!($name), "\"\n",
                        ".section __TEXT,__objc_methname,cstring_literals\n",
                        "Lload_", stringify!($name), ": .asciz \"load\"\n",
                        ".section __TEXT,__objc_methtype,cstring_literals\n",
                        "Ltype_", stringify!($name), ": .asciz \"v16@0:8\"\n",
                        ".section __DATA,__objc_const\n.p2align 3\n",
                        "__OBJC_$_CLASS_METHODS_", stringify!($name), ":\n",
                        ".long 24, 1\n",
                        ".quad Lload_", stringify!($name), ", Ltype_", stringify!($name), ", {load}\n",
                        ".private_extern _CIDRE_META_RO_", stringify!($name), "\n",
                        "_CIDRE_META_RO_", stringify!($name), ":\n",
                        ".long 129, 40, 40, 0\n", // RO_META | RO_IS_ARC
                        ".quad 0, Lname_", stringify!($name), ", __OBJC_$_CLASS_METHODS_", stringify!($name), "\n",
                        ".quad 0, 0, 0, 0\n",
                        ".if {size}\n",
                        ".section __DATA,__objc_ivar\n.p2align 2\n",
                        ".private_extern _OBJC_IVAR_$_", stringify!($name), ".cidre_inner\n",
                        "_OBJC_IVAR_$_", stringify!($name), ".cidre_inner: .long 8\n",
                        ".section __TEXT,__objc_methname,cstring_literals\n",
                        "Livarname_", stringify!($name), ": .asciz \"cidre_inner\"\n",
                        ".section __TEXT,__objc_methtype,cstring_literals\n",
                        "Livartype_", stringify!($name), ": .asciz \"?\"\n",
                        ".section __DATA,__objc_const\n.p2align 3\n",
                        "__OBJC_$_INSTANCE_VARIABLES_", stringify!($name), ":\n",
                        ".long 32, 1\n",
                        ".quad _OBJC_IVAR_$_", stringify!($name), ".cidre_inner\n",
                        ".quad Livarname_", stringify!($name), ", Livartype_", stringify!($name), "\n",
                        ".long 3, {size}\n",
                        ".endif\n",
                        ".private_extern _CIDRE_RO_", stringify!($name), "\n",
                        "_CIDRE_RO_", stringify!($name), ":\n",
                        ".long 128, 8, 8 + {size}, 0\n", // RO_IS_ARC
                        ".quad 0, Lname_", stringify!($name), ", 0, 0\n",
                        ".if {size}\n.quad __OBJC_$_INSTANCE_VARIABLES_", stringify!($name), "\n.else\n.quad 0\n.endif\n",
                        ".quad 0, 0\n",
                        ".section __DATA,__objc_classlist,regular,no_dead_strip\n.p2align 3\n",
                        ".quad {class}\n",
                        ".section __DATA,__objc_nlclslist,regular,no_dead_strip\n.p2align 3\n",
                        ".quad {class}\n.text",
                    ),
                    size = const IVAR_SIZE,
                    class = sym CLASS,
                    load = sym load,
                );
            }
        };
    };
}

#[cfg(all(test, target_pointer_width = "64"))]
mod tests {
    use crate::{define_obj_type, ns, ns::MachPortDelegate, objc, objc::Obj};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    define_obj_type!(Delegate, (), CIDRE_STATIC_DELEGATE, static);
    define_obj_type!(Parent(ns::Id), u64, CIDRE_STATIC_PARENT, static);
    define_obj_type!(Child(Parent), u64, CIDRE_STATIC_CHILD, static);

    #[derive(Default)]
    struct State {
        messages: usize,
        drops: Arc<AtomicUsize>,
    }

    impl Drop for State {
        fn drop(&mut self) {
            self.drops.fetch_add(1, Ordering::SeqCst);
        }
    }

    define_obj_type!(
        PortDelegate + ns::MachPortDelegateImpl,
        State,
        CIDRE_STATIC_PORT_DELEGATE,
        static
    );

    impl MachPortDelegate for PortDelegate {}

    #[objc::add_methods]
    impl ns::MachPortDelegateImpl for PortDelegate {
        extern "C" fn impl_handle_mach_message(
            &mut self,
            _cmd: Option<&objc::Sel>,
            _msg: *mut std::ffi::c_void,
        ) {
            self.inner_mut().messages += 1;
        }
    }

    #[test]
    fn delegate_callback_and_drop() {
        let drops = Arc::new(AtomicUsize::new(0));
        let mut obj = PortDelegate::with(State {
            messages: 41,
            drops: drops.clone(),
        });
        obj.handle_mach_message(std::ptr::null_mut());
        assert_eq!(obj.inner().messages, 42);
        drop(obj);
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    }

    #[objc::add_methods]
    impl Parent {
        #[objc::overrides(version)]
        fn version() -> isize {
            Self::super_version() + 15
        }

        #[objc::overrides(hash)]
        fn hash(&self) -> usize {
            *self.inner() as usize
        }
    }

    impl Parent {
        #[objc::msg_send(version)]
        fn cls_version() -> isize;
    }

    #[test]
    fn discovered_before_first_access() {
        let cls = unsafe { objc::objc_getClass(c"CIDRE_STATIC_DELEGATE".as_ptr().cast()) }.unwrap();
        assert_eq!(std::ptr::from_ref(cls).cast(), Delegate::cls_ptr());
        let obj = Delegate::new();
        assert!(obj.is_kind_of_class(Delegate::cls()));
    }

    #[test]
    fn adjusts_ivar_offsets_and_dispatches() {
        let mut obj = Child::with(51);
        *Parent::inner_mut(&mut obj) = 42;
        assert_eq!(*obj.inner(), 51);
        assert_eq!(ns::Id::hash(&obj), 42);
        assert_eq!(Parent::cls_version(), 15);
        assert!(Child::inner_offset() > Parent::inner_offset());
        let ivar = Child::cls().instance_var(objc::INNER_IVAR_NAME).unwrap();
        assert_eq!(Child::inner_offset(), ivar.offset() as usize);
    }
}
