use super::Id;

/// Processes an object before the Objective-C runtime throws it. May return a replacement.
#[doc(alias = "objc_exception_preprocessor")]
pub type ExceptionPreprocessor = extern "C" fn(exception: &Id) -> &Id;

/// Installs a process-wide exception preprocessor and returns the previous one.
///
/// # Safety
///
/// The callback must not panic or throw. Call the previous preprocessor to preserve the
/// runtime's exception preparation, including Foundation's original throw stack.
#[doc(alias = "objc_setExceptionPreprocessor")]
pub unsafe fn set_exception_preprocessor(callback: ExceptionPreprocessor) -> ExceptionPreprocessor {
    unsafe { objc_setExceptionPreprocessor(callback) }
}

unsafe extern "C" {
    fn objc_setExceptionPreprocessor(callback: ExceptionPreprocessor) -> ExceptionPreprocessor;
}

// Equivalent to @try { during(ctx); return nil; } @catch (id e) { return e; }.
// Only the callback is protected. The type filter must be id, not a catch-all:
// Rust panics and other foreign exceptions must unwind past this frame.
// Retain before ending the catch, then autorelease for the borrowed result.
macro_rules! catch_frame {
    ($body:literal, $type_info:literal) => {
        core::arch::global_asm!(
            ".text",
            ".p2align 4",
            ".private_extern _cidre_try_catch",
            ".weak_definition _cidre_try_catch",
            "_cidre_try_catch:",
            "Lcidre_begin:",
            ".cfi_startproc",
            ".cfi_personality 155, ___objc_personality_v0",
            ".cfi_lsda 16, Lcidre_lsda",
            $body,
            "Lcidre_end:",
            ".cfi_endproc",
            ".section __TEXT,__gcc_except_tab",
            ".p2align 2",
            "Lcidre_lsda:",
            // No explicit landing pad base. Indirect PC-relative 32-bit type table.
            ".byte 255, 155",
            ".uleb128 Lcidre_types_end-Lcidre_types_base",
            "Lcidre_types_base:",
            ".byte 1", // ULEB128 call-site offsets
            ".uleb128 Lcidre_sites_end-Lcidre_sites",
            "Lcidre_sites:",
            ".uleb128 Lcidre_call-Lcidre_begin",
            ".uleb128 Lcidre_return-Lcidre_call",
            ".uleb128 Lcidre_catch-Lcidre_begin",
            ".byte 1", // first action
            ".uleb128 Lcidre_return-Lcidre_begin",
            ".uleb128 Lcidre_end-Lcidre_return",
            ".byte 0, 0", // no landing pad after the callback
            "Lcidre_sites_end:",
            ".byte 1, 0", // catch type 1, end of action chain
            ".p2align 2",
            "Lcidre_id:",
            $type_info,
            "Lcidre_types_end:",
            ".text",
        );
    };
}

#[cfg(target_arch = "aarch64")]
catch_frame!(
    "
    stp x20, x19, [sp, #-32]!
    stp x29, x30, [sp, #16]
    add x29, sp, #16
    .cfi_def_cfa x29, 16
    .cfi_offset x30, -8
    .cfi_offset x29, -16
    .cfi_offset x19, -24
    .cfi_offset x20, -32
    mov x8, x0
    mov x0, x1
Lcidre_call:
    blr x8
Lcidre_return:
    mov x0, #0
Lcidre_done:
    ldp x29, x30, [sp, #16]
    ldp x20, x19, [sp], #32
    ret
Lcidre_catch:
    bl _objc_begin_catch
    bl _objc_retain
    mov x19, x0
    bl _objc_end_catch
    mov x0, x19
    bl _objc_autorelease
    b Lcidre_done
    ",
    ".long _OBJC_EHTYPE_id@GOT-Lcidre_id"
);

#[cfg(target_arch = "x86_64")]
catch_frame!(
    "
    push rbp
    .cfi_def_cfa_offset 16
    .cfi_offset rbp, -16
    mov rbp, rsp
    .cfi_def_cfa_register rbp
    push rbx
    push rax
    .cfi_offset rbx, -24
    mov rax, rdi
    mov rdi, rsi
Lcidre_call:
    call rax
Lcidre_return:
    xor eax, eax
Lcidre_done:
    add rsp, 8
    pop rbx
    pop rbp
    ret
Lcidre_catch:
    mov rdi, rax
    call _objc_begin_catch
    mov rdi, rax
    call _objc_retain
    mov rbx, rax
    call _objc_end_catch
    mov rdi, rbx
    call _objc_autorelease
    jmp Lcidre_done
    ",
    ".long _OBJC_EHTYPE_id@GOTPCREL+4"
);

pub fn try_catch<'ar, F: FnOnce() -> R, R>(f: F) -> Result<R, &'ar Id> {
    use std::ffi::c_void;

    unsafe extern "C-unwind" {
        fn cidre_try_catch<'a>(
            during: unsafe extern "C-unwind" fn(*mut c_void),
            ctx: *mut c_void,
        ) -> Option<&'a Id>;
    }

    struct Context<F, R> {
        f: Option<F>,
        result: Option<R>,
    }

    unsafe extern "C-unwind" fn during<F: FnOnce() -> R, R>(ctx: *mut c_void) {
        let ctx = unsafe { &mut *ctx.cast::<Context<F, R>>() };
        ctx.result = Some(ctx.f.take().unwrap()());
    }

    let mut ctx = Context {
        f: Some(f),
        result: None,
    };
    // The trampoline invokes during exactly once, synchronously.
    match unsafe { cidre_try_catch(during::<F, R>, std::ptr::from_mut(&mut ctx).cast()) } {
        None => Ok(ctx.result.unwrap()),
        Some(e) => Err(e),
    }
}
