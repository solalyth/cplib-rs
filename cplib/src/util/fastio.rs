//! 高速入出力ライブラリ (Library Checker 向け)
//!
//! - Unix (ジャッジ環境): `lseek` + `mmap` (パイプ時は `read(0)` にフォールバック) と `write(1)` syscall
//! - 非 Unix (Windows 等のローカル環境): 標準の `stdin` / `stdout` を使用
//! - 入力: 8 桁 / 4 桁 SWAR パース（終端残りバイト数ガード付きでページ境界安全）
//! - 出力: 4 桁ルックアップテーブル (40 KB) + 固定長バッファ (256 KiB) への直接 `write_unaligned`

use std::{io::Write, marker::PhantomData};

const BUF_SIZE: usize = 1 << 18; // 256 KiB
const MIN_SPARE: usize = 64;

static LUT4: [u8; 40_000] = {
    let mut table = [b'0'; 40_000];
    let mut i = 0;
    while i < 10_000 {
        table[4 * i] += (i / 1000) as u8;
        table[4 * i + 1] += (i / 100 % 10) as u8;
        table[4 * i + 2] += (i / 10 % 10) as u8;
        table[4 * i + 3] += (i % 10) as u8;
        i += 1;
    }
    table
};

#[cfg(unix)]
mod sys {
    use std::ptr::null_mut;

    const PROT_READ: i32 = 1;
    const MAP_PRIVATE: i32 = 2;
    const SEEK_END: i32 = 2;

    unsafe extern "C" {
        fn lseek(fd: i32, offset: i64, whence: i32) -> i64;
        fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut u8;
        fn read(fd: i32, buf: *mut u8, count: usize) -> isize;
        fn write(fd: i32, buf: *const u8, count: usize) -> isize;
    }

    pub fn read_stdin_static() -> &'static [u8] {
        unsafe {
            let len = lseek(0, 0, SEEK_END);
            if len > 0 {
                let ptr = mmap(null_mut(), len as usize, PROT_READ, MAP_PRIVATE, 0, 0);
                if ptr != (!0usize as *mut u8) {
                    return std::slice::from_raw_parts(ptr, len as usize);
                }
                lseek(0, 0, 0);
            }
            let mut buf = Vec::with_capacity(1 << 16);
            let mut tmp = [0u8; 1 << 16];
            loop {
                let n = read(0, tmp.as_mut_ptr(), tmp.len());
                if n > 0 {
                    buf.extend_from_slice(&tmp[..n as usize]);
                } else if n == 0 {
                    break;
                } else if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
                    break;
                }
            }
            Box::leak(buf.into_boxed_slice())
        }
    }

    pub fn write_stdout_all(mut buf: &[u8]) {
        unsafe {
            while !buf.is_empty() {
                let n = write(1, buf.as_ptr(), buf.len());
                if n > 0 {
                    buf = &buf[n as usize..];
                } else if n < 0 && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                    continue;
                } else {
                    break;
                }
            }
        }
    }
}

#[cfg(not(unix))]
mod sys {
    use std::io::{Read, Write};

    pub fn read_stdin_static() -> &'static [u8] {
        let mut buf = Vec::new();
        std::io::stdin().read_to_end(&mut buf).unwrap();
        Box::leak(buf.into_boxed_slice())
    }

    pub fn write_stdout_all(buf: &[u8]) {
        let mut out = std::io::stdout().lock();
        out.write_all(buf).unwrap();
        out.flush().unwrap();
    }
}

/// `(FastInput::stdin(), FastOutput::stdout())` を返す。
pub fn fastio() -> (FastInput<'static>, FastOutput) {
    (FastInput::stdin(), FastOutput::stdout())
}

// =============================================================================
// FastInput
// =============================================================================

pub struct FastInput<'a> {
    ptr: *const u8,
    end: *const u8,
    _marker: PhantomData<&'a [u8]>,
}

impl FastInput<'static> {
    pub fn stdin() -> Self {
        Self::from_slice(sys::read_stdin_static())
    }
}

impl<'a> FastInput<'a> {
    pub fn from_slice(buf: &'a [u8]) -> Self {
        let ptr = buf.as_ptr();
        let end = unsafe { ptr.add(buf.len()) };
        Self { ptr, end, _marker: PhantomData }
    }

    #[inline(always)]
    fn rem(&self) -> usize {
        (self.end as usize) - (self.ptr as usize)
    }

    #[inline(always)]
    pub fn skip_ws(&mut self) {
        unsafe {
            while self.ptr < self.end && *self.ptr <= b' ' {
                self.ptr = self.ptr.add(1);
            }
        }
    }

    #[inline(always)]
    pub fn is_eof(&mut self) -> bool {
        self.skip_ws();
        self.ptr >= self.end
    }

    // shortcut: assumes valid non-EOF input for max speed, add bounds check if untrusted input is ever parsed
    #[inline(always)]
    pub fn byte(&mut self) -> u8 {
        self.skip_ws();
        unsafe {
            let b = *self.ptr;
            self.ptr = self.ptr.add(1);
            b
        }
    }

    #[inline(always)]
    pub fn char(&mut self) -> char {
        self.byte() as char
    }

    /// 次の空白区切りトークンをゼロコピーで `&[u8]` として返す。
    #[inline(always)]
    pub fn bytes(&mut self) -> &'a [u8] {
        self.skip_ws();
        let start = self.ptr;
        unsafe {
            while self.ptr < self.end && *self.ptr > b' ' {
                self.ptr = self.ptr.add(1);
            }
            let len = (self.ptr as usize) - (start as usize);
            std::slice::from_raw_parts(start, len)
        }
    }

    #[inline(always)]
    pub fn str(&mut self) -> &'a str {
        std::str::from_utf8(self.bytes()).unwrap()
    }

    #[inline(always)]
    pub fn string(&mut self) -> String {
        self.str().to_owned()
    }

    #[inline(always)]
    pub fn chars(&mut self) -> Vec<char> {
        self.str().chars().collect()
    }

    #[inline(always)]
    fn parse_8digits(&mut self) -> Option<u64> {
        if self.rem() < 8 {
            return None;
        }
        let mut val = unsafe { (self.ptr as *const u64).read_unaligned().to_le() };
        val ^= 0x3030_3030_3030_3030;
        if val & 0xf0f0_f0f0_f0f0_f0f0 != 0 {
            return None;
        }
        self.ptr = unsafe { self.ptr.add(8) };
        val = (val.wrapping_mul((10 << 8) + 1) >> 8) & 0x00ff_00ff_00ff_00ff;
        val = (val.wrapping_mul((100 << 16) + 1) >> 16) & 0x0000_ffff_0000_ffff;
        val = val.wrapping_mul((10000 << 32) + 1) >> 32;
        Some(val)
    }

    #[inline(always)]
    fn parse_4digits(&mut self) -> Option<u64> {
        if self.rem() < 4 {
            return None;
        }
        let mut val = unsafe { (self.ptr as *const u32).read_unaligned().to_le() };
        val ^= 0x3030_3030;
        if val & 0xf0f0_f0f0 != 0 {
            return None;
        }
        self.ptr = unsafe { self.ptr.add(4) };
        val = (val.wrapping_mul((10 << 8) + 1) >> 8) & 0x00ff_00ff;
        val = val.wrapping_mul((100 << 16) + 1) >> 16;
        Some(val as u64)
    }

    #[inline(always)]
    fn parse_digits(&mut self, mut val: u64) -> u64 {
        unsafe {
            while self.ptr < self.end {
                let b = *self.ptr;
                self.ptr = self.ptr.add(1);
                if b <= b' ' {
                    break;
                }
                val = val * 10 + (b - b'0') as u64;
            }
        }
        val
    }

    #[inline(always)]
    fn parse_u32_raw(&mut self) -> u32 {
        let val = if let Some(x) = self.parse_8digits() {
            x
        } else if let Some(x) = self.parse_4digits() {
            x
        } else {
            0
        };
        self.parse_digits(val) as u32
    }

    #[inline(always)]
    fn parse_u64_raw(&mut self) -> u64 {
        let val = if let Some(x) = self.parse_8digits() {
            if let Some(y) = self.parse_8digits() {
                x * 100_000_000 + y
            } else if let Some(y) = self.parse_4digits() {
                x * 10_000 + y
            } else {
                x
            }
        } else if let Some(x) = self.parse_4digits() {
            x
        } else {
            0
        };
        self.parse_digits(val)
    }

    #[inline(always)]
    fn parse_sign(&mut self) -> bool {
        unsafe {
            if self.ptr < self.end {
                let b = *self.ptr;
                if b == b'-' {
                    self.ptr = self.ptr.add(1);
                    return true;
                } else if b == b'+' {
                    self.ptr = self.ptr.add(1);
                }
            }
        }
        false
    }

    #[inline(always)]
    pub fn u32(&mut self) -> u32 {
        self.skip_ws();
        self.parse_u32_raw()
    }

    #[inline(always)]
    pub fn i32(&mut self) -> i32 {
        self.skip_ws();
        let neg = self.parse_sign();
        let val = self.parse_u32_raw();
        if neg { val.wrapping_neg() as i32 } else { val as i32 }
    }

    #[inline(always)]
    pub fn u64(&mut self) -> u64 {
        self.skip_ws();
        self.parse_u64_raw()
    }

    #[inline(always)]
    pub fn i64(&mut self) -> i64 {
        self.skip_ws();
        let neg = self.parse_sign();
        let val = self.parse_u64_raw();
        if neg { val.wrapping_neg() as i64 } else { val as i64 }
    }

    #[inline(always)] pub fn usize(&mut self) -> usize { self.u64() as usize }
    #[inline(always)] pub fn usize1(&mut self) -> usize { self.usize() - 1 }
    #[inline(always)] pub fn isize(&mut self) -> isize { self.i64() as isize }
    #[inline(always)] pub fn f64(&mut self) -> f64 { self.str().parse().unwrap() }
    #[inline(always)] pub fn f32(&mut self) -> f32 { self.str().parse().unwrap() }

    #[inline(always)]
    pub fn read<T: Readable>(&mut self) -> T::Output {
        T::read(self)
    }

    pub fn vec<T: Readable>(&mut self, n: usize) -> Vec<T::Output> {
        (0..n).map(|_| T::read(self)).collect()
    }
}

pub trait Readable {
    type Output;
    fn read(sc: &mut FastInput<'_>) -> Self::Output;
}

pub struct Usize1;
pub struct Bytes;
pub struct Chars;

impl Readable for Usize1 { type Output = usize; #[inline(always)] fn read(sc: &mut FastInput<'_>) -> usize { sc.usize1() } }
impl Readable for Bytes { type Output = Vec<u8>; #[inline(always)] fn read(sc: &mut FastInput<'_>) -> Vec<u8> { sc.bytes().to_vec() } }
impl Readable for Chars { type Output = Vec<char>; #[inline(always)] fn read(sc: &mut FastInput<'_>) -> Vec<char> { sc.chars() } }

macro_rules! impl_readable {
    ($($t:ty => $f:ident),+ $(,)?) => { $(
        impl Readable for $t {
            type Output = $t;
            #[inline(always)]
            fn read(sc: &mut FastInput<'_>) -> $t { sc.$f() }
        }
    )+ };
}
impl_readable!(
    usize => usize, isize => isize,
    u32 => u32, u64 => u64,
    i32 => i32, i64 => i64,
    f32 => f32, f64 => f64,
    char => char, String => string,
);

impl Readable for u8 {
    type Output = u8;
    #[inline(always)]
    fn read(sc: &mut FastInput<'_>) -> u8 { sc.u32() as u8 }
}

macro_rules! impl_readable_tuple {
    ($($T:ident),+) => {
        impl<$($T: Readable),+> Readable for ($($T,)+) {
            type Output = ($($T::Output,)+);
            #[inline(always)]
            fn read(sc: &mut FastInput<'_>) -> Self::Output {
                ($($T::read(sc),)+)
            }
        }
    };
}
impl_readable_tuple!(A, B);
impl_readable_tuple!(A, B, C);
impl_readable_tuple!(A, B, C, D);
impl_readable_tuple!(A, B, C, D, E);

impl<T: Readable, const N: usize> Readable for [T; N] {
    type Output = [T::Output; N];
    #[inline(always)]
    fn read(sc: &mut FastInput<'_>) -> Self::Output {
        std::array::from_fn(|_| T::read(sc))
    }
}

// =============================================================================
// FastOutput
// =============================================================================

pub struct FastOutput {
    buf: Box<[u8]>,
    pos: usize,
    sink: Option<Vec<u8>>, // None => stdout, Some => テスト用メモリ出力
}

impl FastOutput {
    pub fn stdout() -> Self {
        Self {
            buf: vec![0u8; BUF_SIZE].into_boxed_slice(),
            pos: 0,
            sink: None,
        }
    }

    /// テスト用: 標準出力へ流さず内部バッファに溜めるインスタンスを作る。
    pub fn in_memory() -> Self {
        Self {
            buf: vec![0u8; BUF_SIZE].into_boxed_slice(),
            pos: 0,
            sink: Some(Vec::new()),
        }
    }

    pub fn into_bytes(mut self) -> Vec<u8> {
        self.flush();
        self.sink.take().unwrap_or_default()
    }

    #[cold]
    #[inline(never)]
    pub fn flush(&mut self) {
        if self.pos == 0 { return; }
        let slice = &self.buf[..self.pos];
        if let Some(sink) = &mut self.sink {
            sink.extend_from_slice(slice);
        } else {
            sys::write_stdout_all(slice);
        }
        self.pos = 0;
    }

    #[inline(always)]
    fn ensure(&mut self, n: usize) {
        if BUF_SIZE - self.pos < n {
            self.flush();
        }
    }

    #[inline(always)]
    unsafe fn write_byte_unchecked(&mut self, b: u8) {
        unsafe { *self.buf.as_mut_ptr().add(self.pos) = b; }
        self.pos += 1;
    }

    #[inline(always)]
    unsafe fn write_4digits_unchecked<const LZ: bool>(&mut self, n: usize) {
        let offset = if LZ {
            0
        } else {
            (n < 10) as usize + (n < 100) as usize + (n < 1000) as usize
        };
        unsafe {
            let src = LUT4.as_ptr().add(4 * n + offset) as *const u32;
            let dst = self.buf.as_mut_ptr().add(self.pos) as *mut u32;
            dst.write_unaligned(src.read_unaligned());
        }
        self.pos += 4 - offset;
    }

    #[inline(always)]
    unsafe fn write_u32_unchecked(&mut self, val: u32) {
        unsafe {
            if val >= 1_0000_0000 {
                self.write_4digits_unchecked::<false>((val / 1_0000_0000) as usize);
                self.write_4digits_unchecked::<true>((val / 1_0000 % 1_0000) as usize);
                self.write_4digits_unchecked::<true>((val % 1_0000) as usize);
            } else if val >= 1_0000 {
                self.write_4digits_unchecked::<false>((val / 1_0000) as usize);
                self.write_4digits_unchecked::<true>((val % 1_0000) as usize);
            } else {
                self.write_4digits_unchecked::<false>(val as usize);
            }
        }
    }

    #[inline(always)]
    unsafe fn write_u64_unchecked(&mut self, val: u64) {
        unsafe {
            if val >= 1_0000_0000_0000_0000 {
                let hi = (val / 1_0000_0000) as u64;
                let lo = (val % 1_0000_0000) as u32;
                self.write_4digits_unchecked::<false>((hi / 1_0000_0000) as usize);
                self.write_4digits_unchecked::<true>((hi / 1_0000 % 1_0000) as usize);
                self.write_4digits_unchecked::<true>((hi % 1_0000) as usize);
                self.write_4digits_unchecked::<true>((lo / 1_0000) as usize);
                self.write_4digits_unchecked::<true>((lo % 1_0000) as usize);
            } else if val >= 1_0000_0000 {
                let hi = (val / 1_0000_0000) as u32;
                let lo = (val % 1_0000_0000) as u32;
                if hi >= 1_0000 {
                    self.write_4digits_unchecked::<false>((hi / 1_0000) as usize);
                    self.write_4digits_unchecked::<true>((hi % 1_0000) as usize);
                } else {
                    self.write_4digits_unchecked::<false>(hi as usize);
                }
                self.write_4digits_unchecked::<true>((lo / 1_0000) as usize);
                self.write_4digits_unchecked::<true>((lo % 1_0000) as usize);
            } else {
                self.write_u32_unchecked(val as u32);
            }
        }
    }

    #[inline(always)]
    pub fn byte(&mut self, b: u8) {
        self.ensure(1);
        unsafe { self.write_byte_unchecked(b); }
    }

    #[inline(always)]
    pub fn bytes(&mut self, s: &[u8]) {
        let len = s.len();
        if len <= BUF_SIZE - self.pos {
            unsafe {
                std::ptr::copy_nonoverlapping(s.as_ptr(), self.buf.as_mut_ptr().add(self.pos), len);
            }
            self.pos += len;
        } else {
            self.flush();
            if len <= BUF_SIZE {
                unsafe {
                    std::ptr::copy_nonoverlapping(s.as_ptr(), self.buf.as_mut_ptr(), len);
                }
                self.pos = len;
            } else if let Some(sink) = &mut self.sink {
                sink.extend_from_slice(s);
            } else {
                sys::write_stdout_all(s);
            }
        }
    }

    #[inline(always)] pub fn space(&mut self) { self.byte(b' '); }
    #[inline(always)] pub fn ln(&mut self) { self.byte(b'\n'); }

    #[inline(always)]
    pub fn write<T: Writable>(&mut self, v: T) {
        v.write_to(self);
    }

    #[inline(always)]
    pub fn writeln<T: Writable>(&mut self, v: T) {
        v.write_to(self);
        self.byte(b'\n');
    }

    pub fn iter<T: Writable>(&mut self, iter: impl IntoIterator<Item = T>, sep: u8) {
        let mut it = iter.into_iter();
        if let Some(first) = it.next() {
            first.write_to(self);
            for v in it {
                self.byte(sep);
                v.write_to(self);
            }
        }
        self.byte(b'\n');
    }
}

impl Drop for FastOutput {
    fn drop(&mut self) {
        self.flush();
    }
}

pub trait Writable {
    fn write_to(&self, out: &mut FastOutput);
}

impl<T: Writable + ?Sized> Writable for &T {
    #[inline(always)]
    fn write_to(&self, out: &mut FastOutput) { (*self).write_to(out); }
}

impl Writable for u8 {
    #[inline(always)]
    fn write_to(&self, out: &mut FastOutput) {
        out.ensure(MIN_SPARE);
        unsafe { out.write_4digits_unchecked::<false>(*self as usize); }
    }
}
impl Writable for u32 {
    #[inline(always)]
    fn write_to(&self, out: &mut FastOutput) {
        out.ensure(MIN_SPARE);
        unsafe { out.write_u32_unchecked(*self); }
    }
}
impl Writable for u64 {
    #[inline(always)]
    fn write_to(&self, out: &mut FastOutput) {
        out.ensure(MIN_SPARE);
        unsafe { out.write_u64_unchecked(*self); }
    }
}
impl Writable for usize {
    #[inline(always)]
    fn write_to(&self, out: &mut FastOutput) {
        out.ensure(MIN_SPARE);
        unsafe { out.write_u64_unchecked(*self as u64); }
    }
}

impl Writable for i32 {
    #[inline(always)]
    fn write_to(&self, out: &mut FastOutput) {
        out.ensure(MIN_SPARE);
        unsafe {
            if *self < 0 { out.write_byte_unchecked(b'-'); }
            out.write_u32_unchecked(self.unsigned_abs());
        }
    }
}
impl Writable for i64 {
    #[inline(always)]
    fn write_to(&self, out: &mut FastOutput) {
        out.ensure(MIN_SPARE);
        unsafe {
            if *self < 0 { out.write_byte_unchecked(b'-'); }
            out.write_u64_unchecked(self.unsigned_abs());
        }
    }
}
impl Writable for isize {
    #[inline(always)]
    fn write_to(&self, out: &mut FastOutput) {
        (*self as i64).write_to(out);
    }
}

impl Writable for f32 {
    fn write_to(&self, out: &mut FastOutput) {
        let mut tmp = Vec::with_capacity(32);
        let _ = write!(tmp, "{self}");
        out.bytes(&tmp);
    }
}
impl Writable for f64 {
    fn write_to(&self, out: &mut FastOutput) {
        let mut tmp = Vec::with_capacity(32);
        let _ = write!(tmp, "{self}");
        out.bytes(&tmp);
    }
}

impl Writable for char {
    #[inline(always)]
    fn write_to(&self, out: &mut FastOutput) {
        let mut tmp = [0u8; 4];
        out.bytes(self.encode_utf8(&mut tmp).as_bytes());
    }
}

impl Writable for bool {
    #[inline(always)]
    fn write_to(&self, out: &mut FastOutput) {
        out.bytes(if *self { b"Yes" } else { b"No" });
    }
}

impl Writable for str {
    #[inline(always)]
    fn write_to(&self, out: &mut FastOutput) { out.bytes(self.as_bytes()); }
}

impl Writable for String {
    #[inline(always)]
    fn write_to(&self, out: &mut FastOutput) { out.bytes(self.as_bytes()); }
}

impl<T: Writable> Writable for [T] {
    fn write_to(&self, out: &mut FastOutput) {
        for (i, v) in self.iter().enumerate() {
            if i > 0 { out.byte(b' '); }
            v.write_to(out);
        }
    }
}

impl<T: Writable> Writable for Vec<T> {
    fn write_to(&self, out: &mut FastOutput) { self.as_slice().write_to(out); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fast_input_swar_and_edges() {
        let vals_u64 = [
            0u64, 1, 9, 10, 99, 999, 1000, 9999, 10000,
            99_999_999, 100_000_000, 998_244_353, 1_000_000_007,
            123456789012345678, u64::MAX,
        ];
        let vals_i64 = [
            0i64, -1, -9999, -10000, -99_999_999, -100_000_000,
            -998877665544332211, i64::MIN, i64::MAX,
        ];
        let mut s = String::new();
        for &v in &vals_u64 { s.push_str(&format!("{v} ")); }
        for &v in &vals_i64 { s.push_str(&format!("{v} ")); }
        s.push_str(&format!("{} {} +77 -123 3.5 hello abc 1 2 3 4 99", i32::MIN, u32::MAX));

        let mut sc = FastInput::from_slice(s.as_bytes());
        for &v in &vals_u64 { assert_eq!(sc.u64(), v); }
        for &v in &vals_i64 { assert_eq!(sc.i64(), v); }
        assert_eq!(sc.i32(), i32::MIN);
        assert_eq!(sc.u32(), u32::MAX);
        assert_eq!(sc.i32(), 77);
        assert_eq!(sc.i32(), -123);
        assert!((sc.f64() - 3.5).abs() < 1e-12);
        assert_eq!(sc.bytes(), b"hello");
        assert_eq!(sc.read::<Chars>(), vec!['a', 'b', 'c']);
        assert_eq!(sc.vec::<(Usize1, usize)>(2), vec![(0, 2), (2, 4)]);
        // 末尾改行なし・残り 2 バイトでも安全
        assert_eq!(sc.u64(), 99);
        assert!(sc.is_eof());
    }

    #[test]
    fn test_fast_output_lut4_and_flush() {
        let mut out = FastOutput::in_memory();
        let vals_u64 = [
            0u64, 1, 9, 10, 99, 100, 999, 1000, 9999, 10000,
            99_999_999, 100_000_000, 998_244_353, 9_999_999_999_999_999,
            10_000_000_000_000_000, u64::MAX,
        ];
        let mut expected = String::new();
        for &v in &vals_u64 {
            out.writeln(v);
            expected.push_str(&format!("{v}\n"));
        }
        for &v in &[i32::MIN, -10000, -1, 0, i32::MAX] {
            out.writeln(v);
            expected.push_str(&format!("{v}\n"));
        }
        for &v in &[i64::MIN, -998877665544332211, -1, 0, i64::MAX] {
            out.writeln(v);
            expected.push_str(&format!("{v}\n"));
        }
        out.writeln(true);
        out.writeln(false);
        out.writeln(&vec![1i32, -2, 300]);
        out.iter([10u32, 20, 30], b'\n');
        expected.push_str("Yes\nNo\n1 -2 300\n10\n20\n30\n");

        // BUF_SIZE (256 KiB) を超える大量出力でフラッシュ境界を検証
        let long_str = "a".repeat(BUF_SIZE + 100);
        out.writeln(long_str.as_str());
        expected.push_str(&long_str);
        expected.push('\n');

        let actual = String::from_utf8(out.into_bytes()).unwrap();
        assert_eq!(actual, expected);
    }
}
