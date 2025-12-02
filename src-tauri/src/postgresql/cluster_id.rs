#[derive(Eq, PartialEq, Hash, Copy, Clone)]
pub struct ClusterID {
    id: i64,
}

impl ClusterID {
    pub fn new(id: i64) -> ClusterID {
        ClusterID { id }
    }
}
