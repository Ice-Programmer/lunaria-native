use crate::RepositoryResolver;
use std::sync::Arc;

// #[service] 为具体的服务生成 build trait 实现
pub trait BuildService<C>: Sized {
    fn build(cx: &C) -> anyhow::Result<Self>;
}

impl<C, T> BuildService<C> for Arc<T>
where
    C: RepositoryResolver,
    T: ?Sized + 'static,
{
    fn build(cx: &C) -> anyhow::Result<Self> {
        cx.current_repository::<Self>()
    }
}
