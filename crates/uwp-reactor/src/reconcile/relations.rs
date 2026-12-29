use crate::ir::MountedNode;

pub(crate) fn find_reusable_child(
    children: &[Option<MountedNode>],
    key: Option<&crate::declaration::Key>,
    next_unkeyed: &mut usize,
) -> Option<usize> {
    if let Some(key) = key {
        return children.iter().position(|old| {
            old.as_ref()
                .is_some_and(|old| old.key.as_ref() == Some(key))
        });
    }
    let index = children
        .iter()
        .enumerate()
        .skip(*next_unkeyed)
        .find(|(_, old)| old.as_ref().is_some_and(|old| old.key.is_none()))
        .map(|(index, _)| index);
    if let Some(index) = index {
        *next_unkeyed = index + 1;
    }
    index
}
