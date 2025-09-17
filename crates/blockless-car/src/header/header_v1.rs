use ipld::cid::Cid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize, Serialize)]
pub struct CarHeaderV1 {
    pub roots: Vec<Cid>,
    pub version: u64,
}

impl CarHeaderV1 {
    pub fn new(roots: Vec<Cid>) -> Self {
        Self { roots, version: 1 }
    }
}

impl From<Vec<Cid>> for CarHeaderV1 {
    fn from(roots: Vec<Cid>) -> Self {
        Self::new(roots)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use ipld::cid::Cid;
    use ipld_cbor::DAG_CBOR_CODE;
    use multihash_codetable::{Code, MultihashDigest};

    #[test]
    fn test_head_v1() {
        let digest = Code::Blake2b256.digest(b"test");
        let cid = Cid::new_v1(DAG_CBOR_CODE, digest);
        let header = CarHeaderV1::new(vec![cid]);
        let bytes = ipld_cbor::to_vec(&header).unwrap();
        assert_eq!(
            ipld_cbor::from_slice::<CarHeaderV1>(&bytes).unwrap(),
            header
        );
    }
}
