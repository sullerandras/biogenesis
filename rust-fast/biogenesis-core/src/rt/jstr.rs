//! Java strings (nullable, immutable, compared and concatenated like Java does).
use std::borrow::Cow;

#[derive(Clone, PartialEq, Eq, Debug, Hash)]
pub struct JStr(pub Option<Cow<'static, str>>);

impl JStr {
    pub const NULL: JStr = JStr(None);
    pub const fn lit(s: &'static str) -> JStr {
        JStr(Some(Cow::Borrowed(s)))
    }
    pub fn owned(s: String) -> JStr {
        JStr(Some(Cow::Owned(s)))
    }
    #[inline]
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
    /// The text, after Java's null check.
    pub fn s(&self) -> &str {
        match &self.0 {
            Some(s) => s,
            None => panic!("java.lang.NullPointerException (String)"),
        }
    }
    /// The text as Java's string concatenation sees it ("null" for null).
    pub fn display(&self) -> &str {
        match &self.0 {
            Some(s) => s,
            None => "null",
        }
    }
    pub fn concat(a: &JStr, b: &JStr) -> JStr {
        let (a, b) = (a.display(), b.display());
        let mut s = String::with_capacity(a.len() + b.len());
        s.push_str(a);
        s.push_str(b);
        JStr::owned(s)
    }
    pub fn from_char(c: u16) -> JStr {
        JStr::owned(char::from_u32(c as u32).unwrap_or('\u{fffd}').to_string())
    }
    pub fn from_int(v: i32) -> JStr {
        JStr::owned(v.to_string())
    }
    pub fn toCharArray_(&self) -> Vec<u16> {
        self.s().encode_utf16().collect()
    }
    pub fn replace_cc(&self, from: u16, to: u16) -> JStr {
        let v: Vec<u16> = self.s().encode_utf16().map(|c| if c == from { to } else { c }).collect();
        JStr::owned(String::from_utf16_lossy(&v))
    }
    pub fn length_(&self) -> i32 {
        self.s().encode_utf16().count() as i32
    }
}
