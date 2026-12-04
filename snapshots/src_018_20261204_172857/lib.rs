// lib.rs
// Date: Fri Dec 04 2026
// Educational and Practice Rust Programming Language Code

// Dependency: ...

// Kernel Version: 7.3.4-300.fc45.x86_64

// rustc 1.102.0-nightly (6c709eb42 2026-11-25)
// binary: rustc
// commit-hash: 6c709eb428d472a3c3d93681c1ba37d44a1c27cf
// commit-date: 2026-11-25
// host: x86_64-unknown-linux-gnu
// release: 1.102.0-nightly
// LLVM version: 23.1.6

// cargo 1.102.0-nightly (ae8f06eb4 2026-11-21)
// release: 1.102.0-nightly
// commit-hash: ae8f06eb41b8c4a534d0f280f1b9d287f45ead73
// commit-date: 2026-11-21
// host: x86_64-unknown-linux-gnu
// libgit2: 1.9.6 (sys:0.21.0 vendored)
// libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
// ssl: OpenSSL 3.6.3 9 Jun 2026
// os: Fedora 45.0.0 [64-bit]

use std::{fmt::Display, ops::Add};

#[derive(Debug)]
pub struct Pair<T> {
    first: T,
    second: T,
}

//-----------------------------

impl<T> Display for Pair<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[first:{}, second:{}]", self.first, self.second)
    }
}

//-----------------------------

impl<T> Default for Pair<T>
where
    T: Default,
{
    fn default() -> Self {
        Self {
            first: Default::default(),
            second: Default::default(),
        }
    }
}

//-----------------------------

impl<T> PartialEq for Pair<T>
where 
	T: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.first == other.first && self.second == other.second
    }
}

//-----------------------------

impl<T> PartialOrd for Pair<T>
where
    T: PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match self.first.partial_cmp(&other.first) {
            Some(core::cmp::Ordering::Equal) => {}
            ord => return ord,
        }
        self.second.partial_cmp(&other.second)
    }

    fn lt(&self, other: &Self) -> bool {
        self.partial_cmp(other)
            .is_some_and(std::cmp::Ordering::is_lt)
    }

    fn le(&self, other: &Self) -> bool {
        self.partial_cmp(other)
            .is_some_and(std::cmp::Ordering::is_le)
    }

    fn gt(&self, other: &Self) -> bool {
        self.partial_cmp(other)
            .is_some_and(std::cmp::Ordering::is_gt)
    }

    fn ge(&self, other: &Self) -> bool {
        self.partial_cmp(other)
            .is_some_and(std::cmp::Ordering::is_ge)
    }
}

impl<T> Pair<T>
where
    T: Default + Copy,
{
    #[must_use]
    pub fn new() -> Self {
        Self {
            first: T::default(),
            second: T::default(),
        }
    }

    #[must_use]
    pub const fn new_from(first: T, second: T) -> Self {
        Self { first, second }
    }

    pub const fn set_first(&mut self, first: T) {
        self.first = first;
    }

    pub const fn set_second(&mut self, second: T) {
        self.second = second;
    }

    #[must_use]
    pub const fn first(&self) -> T {
        self.first
    }

    #[must_use]
    pub const fn second(&self) -> T {
        self.second
    }
}

//-----------------------------

impl<T> Add<T> for Pair<T>
where
    T: Add<Output = T> + Copy,
{
    type Output = Self;

    fn add(self, rhs: T) -> Self::Output {
        Self {
            first: self.first + rhs,
            second: self.second + rhs,
        }
    }
}
