pub struct Triangle {
    pub p0: usize,
    pub p1: usize,
    pub p2: usize,
}
impl Triangle {
    pub fn new(p0: usize, p1: usize, p2: usize) -> Triangle {
        Triangle { p0, p1, p2 }
    }
}
