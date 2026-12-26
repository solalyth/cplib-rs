//! 標準出力を楽にするライブラリ

#![allow(static_mut_refs, non_camel_case_types)]

use std::{mem::replace, ops::{Not, Shl}, fmt::Write};



static mut BUFFER: Buffer = Buffer { buf: String::new(), endp: false, prev: Previous::LineHead };

pub struct Buffer {
    buf: String,
    /// `out << end` で出力するかどうか
    endp: bool,
    prev: Previous,
}

impl Buffer {
    fn print(&mut self) {
        if self.buf.is_empty() && self.prev == Previous::LineHead {
            if crate::cplib::LOCAL { eprint!("\x1b[32m"); eprintln!("(empty)"); eprint!("\x1b[0m"); }
            return;
        }
        if replace(&mut self.prev, Previous::LineHead) == Previous::LineHead { self.buf.pop(); }
        if crate::cplib::LOCAL {
            eprint!("\x1b[32m");
            println!("{}", self.buf);
            eprint!("\x1b[0m");
        } else {
            println!("{}", self.buf);
        }
        self.buf.clear();
    }
    
    /// フラグと `sp` の反映
    fn space(&mut self, sp: bool) {
        let prev = replace(&mut self.prev, if sp {Previous::Space} else {Previous::NoSpace});
        if (sp || prev == Previous::Space) && prev != Previous::LineHead { self.buf.push(' '); }
    }
}


// `out << x` で type annotation needed になっちゃうので out, out_usp で分ける
#[derive(Clone, Copy)]
pub struct out;
pub struct out_usp;
pub struct end;

#[derive(PartialEq, Eq, Clone, Copy)]
enum Previous {
    Space,
    NoSpace,
    LineHead,
}



impl out {
    pub fn init(endp: bool) {
        unsafe {
            BUFFER.buf.reserve(1<<24); // 1.6e7
            BUFFER.endp = endp;
        }
    }
    
    pub fn print() {
        unsafe { BUFFER.print(); }
    }
    
    // pub fn sp() {
    //     unsafe {
    //         BUFFER.prev = Previous::Space;
    //     }
    // }
    
    pub fn ln() {
        unsafe {
            BUFFER.buf.push('\n');
            BUFFER.prev = Previous::LineHead;
        }
    }
}

impl Not for out {
    type Output = out_usp;
    fn not(self) -> Self::Output { out_usp }
}



/// implement `Shl<Primitive>, Shl<end>` for `end, end_usp`
macro_rules! impl_outs {
    ($($t:ty, $f:expr);+) => { $(
        impl $t {
            fn push<T: Primitive>(v: &T) {
                unsafe {
                    BUFFER.space($f);
                    v.fmt(&mut BUFFER.buf);
                }
            }
        }
        impl<T: Primitive> Shl<T> for $t {
            type Output = Self;
            fn shl(self, rhs: T) -> Self::Output {
                Self::push(&rhs); self
            }
        }
        impl Shl<end> for $t {
            type Output = Self;
            fn shl(self, _: end) -> Self::Output {
                unsafe {
                    BUFFER.buf += "\n";
                    BUFFER.prev = Previous::LineHead;
                    if BUFFER.endp { BUFFER.print(); }
                }
                self
            }
        }
    )+ };
}
impl_outs!(out, true; out_usp, false);






macro_rules! impl_for_slices {
    ($($t:ty),+) => { $(impl_for_slices!($t; out, out_usp);)+ };
    ($t:ty; $($u:ty),+) => { $(
        impl<T: Primitive> Shl<$t> for $u {
            type Output = Self;
            fn shl(self, rhs: $t) -> Self::Output { for v in rhs { Self::push(v); } self }
        }
    )+}
}
impl_for_slices!(&[T], &Vec<T>);




trait Primitive {
    fn fmt(&self, buf: &mut String);
}

macro_rules! impl_primitive {
    ($($t:ty),+) => {
        $(impl_primitive!(@$t); impl_primitive!(@&$t);)+
    };
    (@$t:ty) => {
        impl Primitive for $t {
            fn fmt(&self, buf: &mut String) { write!(buf, "{self}").ok(); }
        }
    }
}
impl_primitive!(char, u32, u64, u128, usize, i32, i64, i128, f32, f64, &str, String);

// impl Primitive for u8 {
//     fn fmt(&self, buf: &mut String) { buf.push(*self as char); }
// }

impl Primitive for bool {
    fn fmt(&self, buf: &mut String) { *buf += if *self { "Yes" } else { "No" }; }
}
