// os/src/task/context.rs
#[repr(C)]
pub struct TaskContext {
    ra: usize,
    s: [usize; 12],
}

impl TaskContext {
    pub fn goto_restore() -> Self {
        extern "C" { fn __restore(cx_addr: usize); }
        Self {
            ra: __restore as *const () as usize,
            s: [0; 12],
        }
    }
}
