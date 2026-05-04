use crate::meltdown::MeltDown;
use crate::structs::generated::postari::{PostariInsertable, PostariPatch};

pub fn validate_postari_insertable(_input: &PostariInsertable) -> ::std::result::Result<(), MeltDown> {
    Ok(())
}

pub fn validate_postari_patch(_input: &PostariPatch) -> ::std::result::Result<(), MeltDown> {
    Ok(())
}
