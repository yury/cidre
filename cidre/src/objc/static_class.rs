//! Mach-O class definitions for `define_obj_type!`.
//!
//! The Objective-C runtime owns and mutates these records. Only form raw
//! addresses here. The superclass and metaclass relocations come from the
//! same binding as `super_cls()`, including for another static Rust class.

use std::ffi::c_void;

// Clang stores the offset in a pointer-sized slot on Intel and a 32-bit
// slot on both arm64 and arm64_32.
#[cfg(target_arch = "x86_64")]
pub type IvarOffset = u64;
#[cfg(target_arch = "aarch64")]
pub type IvarOffset = u32;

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
                use $crate::objc::static_class::ClassRecord;
                const WORD: usize = std::mem::size_of::<usize>();
                const _: () = assert!(std::mem::size_of::<ClassRecord>() == 5 * WORD);
                const IVAR_SIZE: usize = $size;
                const _: () = assert!(WORD + IVAR_SIZE <= u32::MAX as usize);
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

                #[cfg(target_pointer_width = "64")]
                $crate::objc_static_class!(@records $name, ".quad ", "v16@0:8");
                #[cfg(target_pointer_width = "32")]
                $crate::objc_static_class!(@records $name, ".long ", "v8@0:4");
            }
        };
    };
    // Match clang's objc2 class_ro_t, absolute method and ivar lists.
    // Each class_ro_t starts with three u32 fields followed by aligned pointers.
    // On arm64_32 there is no padding before the first pointer.
    (@records $name:ident, $ptr:literal, $encoding:literal) => {
        core::arch::global_asm!(
            concat!(
                ".section __TEXT,__objc_classname,cstring_literals\n",
                "Lname_", stringify!($name), ": .asciz \"", stringify!($name), "\"\n",
                ".section __TEXT,__objc_methname,cstring_literals\n",
                "Lload_", stringify!($name), ": .asciz \"load\"\n",
                ".section __TEXT,__objc_methtype,cstring_literals\n",
                "Ltype_", stringify!($name), ": .asciz \"", $encoding, "\"\n",
                // Keep the method list in its own linker atom (non-L label).
                // Apple's linker may rewrite the list to relative entries.
                ".section __DATA,__objc_const\n.p2align {align}\n",
                "__OBJC_$_CLASS_METHODS_", stringify!($name), ":\n",
                ".long {method_size}, 1\n",
                $ptr, "Lload_", stringify!($name), ", Ltype_", stringify!($name), ", {load}\n",
                ".private_extern _CIDRE_META_RO_", stringify!($name), "\n",
                "_CIDRE_META_RO_", stringify!($name), ":\n",
                ".long 129, {class_size}, {class_size}\n.p2align {align}\n", // RO_META | RO_IS_ARC
                $ptr, "0, Lname_", stringify!($name), ", __OBJC_$_CLASS_METHODS_", stringify!($name), "\n",
                $ptr, "0, 0, 0, 0\n",
                // Start at sizeof(NSObject). The runtime slides the ivar and
                // adjusts the instance size when the superclass is larger.
                ".if {size}\n",
                ".section __DATA,__objc_ivar\n.p2align {offset_align}\n",
                ".private_extern _OBJC_IVAR_$_", stringify!($name), ".cidre_inner\n",
                "_OBJC_IVAR_$_", stringify!($name), ".cidre_inner:\n",
                ".if {offset_align} == 3\n.quad {word}\n.else\n.long {word}\n.endif\n",
                ".section __TEXT,__objc_methname,cstring_literals\n",
                "Livarname_", stringify!($name), ": .asciz \"cidre_inner\"\n",
                ".section __TEXT,__objc_methtype,cstring_literals\n",
                "Livartype_", stringify!($name), ": .asciz \"?\"\n",
                ".section __DATA,__objc_const\n.p2align {align}\n",
                "__OBJC_$_INSTANCE_VARIABLES_", stringify!($name), ":\n",
                ".long {ivar_size}, 1\n",
                $ptr, "_OBJC_IVAR_$_", stringify!($name), ".cidre_inner\n",
                $ptr, "Livarname_", stringify!($name), ", Livartype_", stringify!($name), "\n",
                ".long {align}, {size}\n",
                ".endif\n",
                ".private_extern _CIDRE_RO_", stringify!($name), "\n",
                "_CIDRE_RO_", stringify!($name), ":\n",
                ".long 128, {word}, {word} + {size}\n.p2align {align}\n", // RO_IS_ARC
                $ptr, "0, Lname_", stringify!($name), ", 0, 0\n",
                ".if {size}\n", $ptr, "__OBJC_$_INSTANCE_VARIABLES_", stringify!($name), "\n",
                ".else\n", $ptr, "0\n.endif\n",
                $ptr, "0, 0\n",
                ".section __DATA,__objc_classlist,regular,no_dead_strip\n.p2align {align}\n",
                $ptr, "{class}\n",
                ".section __DATA,__objc_nlclslist,regular,no_dead_strip\n.p2align {align}\n",
                $ptr, "{class}\n.text",
            ),
            word = const WORD,
            align = const WORD.trailing_zeros(),
            offset_align = const std::mem::align_of::<$crate::objc::static_class::IvarOffset>().trailing_zeros(),
            class_size = const std::mem::size_of::<ClassRecord>(),
            method_size = const 3 * WORD,
            ivar_size = const 3 * WORD + 8,
            size = const IVAR_SIZE,
            class = sym CLASS,
            load = sym load,
        );
    };
}

#[cfg(test)]
mod tests {
    use crate::{define_obj_type, objc, objc::Obj};

    define_obj_type!(Delegate, (), CIDRE_STATIC_DELEGATE);

    #[test]
    fn discovered_before_first_access() {
        let cls = unsafe { objc::objc_getClass(c"CIDRE_STATIC_DELEGATE".as_ptr().cast()) }.unwrap();
        assert_eq!(std::ptr::from_ref(cls).cast(), Delegate::cls_ptr());
        let obj = Delegate::new();
        assert!(obj.is_kind_of_class(Delegate::cls()));
    }
}
