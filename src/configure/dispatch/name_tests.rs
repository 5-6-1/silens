//! Configuration names, including the ones a settings file may still carry from before a merge.

use super::*;

#[test]
fn a_retired_name_resolves_to_the_configuration_that_replaced_it() {
    // A settings file written before the merge still has to open the same way.
    let merged = by_name("默认").expect("默认");
    assert_eq!(by_name("纯文本"), Some(merged));
    assert_eq!(by_name("高亮"), Some(merged));
    assert_eq!(by_name("没有这个配置"), None);
}
