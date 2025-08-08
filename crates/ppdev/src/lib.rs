pub mod header;

#[cfg(feature = "basic")]
pub mod basic;

fn from_nix_result<T>(res: ::nix::Result<T>) -> std::io::Result<()> {
    match res {
        Ok(_) => Ok(()),
        Err(err) => Err(err.into()),
    }
}
