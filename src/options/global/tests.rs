use super::*;

#[test]
fn minimal_builder() {
    let global_options = GlobalOptions::builder()
        .project_name("test_project_name".to_string())
        .project_desc("Description for testing".to_string())
        .build();

    assert_eq!(global_options.get_project_name(), "test_project_name".to_string());
    assert_eq!(global_options.get_project_desc(), "Description for testing".to_string());
    assert_eq!(global_options.runner, RunnerOption::Taskfile);
}
