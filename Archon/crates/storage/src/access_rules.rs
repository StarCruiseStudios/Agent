//! Which handles each component may open.

use crate::{Component, Namespace};

/// The one namespace `component` owns and may write, if it owns one.
pub(crate) fn owned_namespace(component: Component) -> Option<Namespace> {
    match component {
        Component::Collect => Some(Namespace::Collect),
        Component::Link => Some(Namespace::Link),
        Component::Analyze => Some(Namespace::Analyze),
        Component::Approve => Some(Namespace::Approve),
        Component::Exposure => Some(Namespace::Exposure),
        Component::Measurement => Some(Namespace::Measurement),
        Component::RuntimeHost => Some(Namespace::RuntimeHost),
        Component::UserSurface => None,
    }
}

/// The namespaces beneath `component`, which it may open read handles for.
///
/// Approve does not read Link, because it builds only on Analyze and Collect.
/// No component reads the runtime host's namespace. An owner reads its own
/// namespace through its write handle, so it is not listed here.
pub(crate) fn readable_namespaces(component: Component) -> &'static [Namespace] {
    use Namespace::{Analyze, Approve, Collect, Link, Measurement};

    match component {
        Component::Collect | Component::RuntimeHost => &[],
        Component::Link => &[Collect],
        Component::Analyze => &[Link, Collect],
        Component::Approve => &[Analyze, Collect],
        Component::Exposure => &[Approve, Analyze, Collect],
        Component::Measurement => &[Approve, Analyze, Link, Collect],
        Component::UserSurface => &[Approve, Analyze, Measurement, Link, Collect],
    }
}

/// Whether a relation in `namespace` may link an item of `other`, which holds
/// only when `other` is beneath the namespace's owner (STO-4).
pub(crate) fn may_refer_to(namespace: Namespace, other: Namespace) -> bool {
    let owner = match namespace {
        Namespace::Collect => Component::Collect,
        Namespace::Link => Component::Link,
        Namespace::Analyze => Component::Analyze,
        Namespace::Approve => Component::Approve,
        Namespace::Exposure => Component::Exposure,
        Namespace::Measurement => Component::Measurement,
        Namespace::RuntimeHost => Component::RuntimeHost,
    };
    readable_namespaces(owner).contains(&other)
}
