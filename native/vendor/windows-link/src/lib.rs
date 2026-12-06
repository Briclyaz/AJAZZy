#![no_std]

#[cfg(all(windows, target_env = "gnu", not(target_abi = "llvm")))]
pub use windows_targets as _targets;

#[cfg(all(windows, target_env = "gnu", not(target_abi = "llvm")))]
#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        #[link(name = "windows.0.52.0")]
        extern $abi {
            $(#[link_name = $link_name])?
            pub fn $($function)*;
        }
    )
}

#[cfg(all(windows, any(not(target_env = "gnu"), target_abi = "llvm"), target_arch = "x86"))]
#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        #[link(name = $library, kind = "raw-dylib", modifiers = "+verbatim", import_name_type = "undecorated")]
        extern $abi {
            $(#[link_name = $link_name])?
            pub fn $($function)*;
        }
    )
}

#[cfg(all(windows, any(not(target_env = "gnu"), target_abi = "llvm"), not(target_arch = "x86")))]
#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        #[link(name = $library, kind = "raw-dylib", modifiers = "+verbatim")]
        extern $abi {
            $(#[link_name = $link_name])?
            pub fn $($function)*;
        }
    )
}

#[cfg(not(windows))]
#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        extern $abi {
            pub fn $($function)*;
        }
    )
}
