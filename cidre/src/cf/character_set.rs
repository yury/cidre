use crate::{arc, cf, define_cf_type};

/// Type of the predefined character sets.
#[doc(alias = "CFCharacterSetPredefinedSet")]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
#[repr(isize)]
pub enum CharSetPredefinedSet {
    /// Control character set (Unicode General Category Cc and Cf)
    #[doc(alias = "kCFCharacterSetControl")]
    Control = 1,

    /// Whitespace character set (Unicode General Category Zs and U0009 CHARACTER TABULATION)
    #[doc(alias = "kCFCharacterSetWhitespace")]
    Whitespace,

    /// Whitespace and Newline character set (Unicode General Category Z*, U000A ~ U000D, and U0085)
    #[doc(alias = "kCFCharacterSetWhitespaceAndNewline")]
    WhitespaceAndNewline,

    /// Decimal digit character set
    #[doc(alias = "kCFCharacterSetDecimalDigit")]
    DecimalDigit,

    /// Letter character set (Unicode General Category L* & M*)
    #[doc(alias = "kCFCharacterSetLetter")]
    Letter,

    /// Lowercase character set (Unicode General Category Ll)
    #[doc(alias = "kCFCharacterSetLowercaseLetter")]
    LowercaseLetter,

    /// Uppercase character set (Unicode General Category Lu and Lt)
    #[doc(alias = "kCFCharacterSetUppercaseLetter")]
    UppercaseLetter,

    /// Non-base character set (Unicode General Category M*)
    #[doc(alias = "kCFCharacterSetNonBase")]
    NonBase,

    /// Canonically decomposable character set
    #[doc(alias = "kCFCharacterSetDecomposable")]
    Decomposable,

    /// Alpha Numeric character set (Unicode General Category L*, M*, & N*)
    #[doc(alias = "kCFCharacterSetAlphaNumeric")]
    AlphaNumeric,

    /// Punctuation character set (Unicode General Category P*)
    #[doc(alias = "kCFCharacterSetPunctuation")]
    Punctuation,

    /// Illegal character set
    #[doc(alias = "kCFCharacterSetIllegal")]
    Illegal,

    /// Titlecase character set (Unicode General Category Lt)
    #[doc(alias = "kCFCharacterSetCapitalizedLetter")]
    CapitalizedLetter,

    /// Symbol character set (Unicode General Category S*)
    #[doc(alias = "kCFCharacterSetSymbol")]
    Symbol,

    /// Newline character set (U000A ~ U000D, U0085, U2028, and U2029)
    #[doc(alias = "kCFCharacterSetNewline")]
    Newline,
}

define_cf_type!(
    #[doc(alias = "CFCharacterSetRef")]
    CharSet(cf::Type)
);

impl CharSet {
    #[doc(alias = "CFCharacterSetGetTypeID")]
    #[inline]
    pub fn type_id() -> cf::TypeId {
        unsafe { CFCharacterSetGetTypeID() }
    }

    /// A predefined set. The system owns it: it lives as long as the process.
    #[doc(alias = "CFCharacterSetGetPredefined")]
    #[inline]
    pub fn predefined(id: CharSetPredefinedSet) -> &'static CharSet {
        unsafe { CFCharacterSetGetPredefined(id) }
    }

    #[doc(alias = "CFCharacterSetCreateWithCharactersInString")]
    #[inline]
    pub fn with_chars_in_string_in(
        string: &cf::String,
        alloc: Option<&cf::Allocator>,
    ) -> Option<arc::R<CharSet>> {
        unsafe { CFCharacterSetCreateWithCharactersInString(alloc, string) }
    }

    #[doc(alias = "CFCharacterSetCreateWithCharactersInString")]
    #[inline]
    pub fn with_chars_in_string(string: &cf::String) -> arc::R<CharSet> {
        unsafe { std::mem::transmute(Self::with_chars_in_string_in(string, None)) }
    }

    /// Whether a UTF-16 code unit is in the set.
    #[doc(alias = "CFCharacterSetIsCharacterMember")]
    #[inline]
    pub fn is_char_member(&self, ch: crate::UniChar) -> bool {
        unsafe { CFCharacterSetIsCharacterMember(self, ch) }
    }

    /// Whether a Unicode scalar value (UTF-32) is in the set.
    #[doc(alias = "CFCharacterSetIsLongCharacterMember")]
    #[inline]
    pub fn is_long_char_member(&self, ch: u32) -> bool {
        unsafe { CFCharacterSetIsLongCharacterMember(self, ch) }
    }

    #[inline]
    pub fn contains(&self, ch: char) -> bool {
        self.is_long_char_member(ch as u32)
    }
}

unsafe extern "C-unwind" {
    fn CFCharacterSetGetTypeID() -> cf::TypeId;
    fn CFCharacterSetGetPredefined(id: CharSetPredefinedSet) -> &'static CharSet;
    fn CFCharacterSetCreateWithCharactersInString(
        alloc: Option<&cf::Allocator>,
        string: &cf::String,
    ) -> Option<arc::R<CharSet>>;
    fn CFCharacterSetIsCharacterMember(set: &CharSet, ch: crate::UniChar) -> bool;
    fn CFCharacterSetIsLongCharacterMember(set: &CharSet, ch: u32) -> bool;
}

#[cfg(test)]
mod tests {
    use crate::cf;

    #[test]
    fn basics() {
        let punct = cf::CharSet::predefined(cf::CharSetPredefinedSet::Punctuation);
        assert!(punct.contains(',') && punct.contains('«') && !punct.contains('a'));
        let symbols = cf::CharSet::predefined(cf::CharSetPredefinedSet::Symbol);
        assert!(symbols.contains('€') && symbols.contains('😀') && !symbols.contains('日'));
        let set = cf::CharSet::with_chars_in_string(cf::str!(c"abc"));
        assert!(set.contains('b') && !set.contains('d'));
    }
}
