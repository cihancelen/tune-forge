#[cfg(test)]
mod tests {
    use super::*;
    use domain::validators::*;

    #[test]
    fn test_validate_handle_success() {
        assert!(validate_handle("user123").is_ok());
        assert!(validate_handle("my-handle").is_ok());
        assert!(validate_handle("user_name").is_ok());
    }

    #[test]
    fn test_validate_handle_too_short() {
        assert!(validate_handle("ab").is_err());
    }

    #[test]
    fn test_validate_handle_too_long() {
        let long_handle = "a".repeat(31);
        assert!(validate_handle(&long_handle).is_err());
    }

    #[test]
    fn test_validate_handle_invalid_characters() {
        assert!(validate_handle("user@123").is_err());
        assert!(validate_handle("user 123").is_err());
        assert!(validate_handle("user.123").is_err());
    }

    #[test]
    fn test_validate_display_name_success() {
        assert!(validate_display_name("John Doe").is_ok());
        assert!(validate_display_name("Artist Name").is_ok());
    }

    #[test]
    fn test_validate_display_name_empty() {
        assert!(validate_display_name("").is_err());
        assert!(validate_display_name("   ").is_err());
    }

    #[test]
    fn test_validate_display_name_too_long() {
        let long_name = "a".repeat(101);
        assert!(validate_display_name(&long_name).is_err());
    }

    #[test]
    fn test_validate_bio_success() {
        assert!(validate_bio("This is my bio").is_ok());
        assert!(validate_bio("").is_ok()); // Bio is optional
    }

    #[test]
    fn test_validate_bio_too_long() {
        let long_bio = "a".repeat(501);
        assert!(validate_bio(&long_bio).is_err());
    }

    #[test]
    fn test_validate_project_title_success() {
        assert!(validate_project_title("My Song").is_ok());
        assert!(validate_project_title("Amazing Track").is_ok());
    }

    #[test]
    fn test_validate_project_title_empty() {
        assert!(validate_project_title("").is_err());
        assert!(validate_project_title("   ").is_err());
    }

    #[test]
    fn test_validate_project_title_too_long() {
        let long_title = "a".repeat(101);
        assert!(validate_project_title(&long_title).is_err());
    }

    #[test]
    fn test_validate_bpm_success() {
        assert!(validate_bpm(60).is_ok());
        assert!(validate_bpm(120).is_ok());
        assert!(validate_bpm(200).is_ok());
    }

    #[test]
    fn test_validate_bpm_too_low() {
        assert!(validate_bpm(59).is_err());
    }

    #[test]
    fn test_validate_bpm_too_high() {
        assert!(validate_bpm(201).is_err());
    }

    #[test]
    fn test_validate_key_success() {
        assert!(validate_key("C").is_ok());
        assert!(validate_key("C#").is_ok());
        assert!(validate_key("Db").is_ok());
        assert!(validate_key("F#").is_ok());
        assert!(validate_key("Bb").is_ok());
    }

    #[test]
    fn test_validate_key_invalid() {
        assert!(validate_key("H").is_err());
        assert!(validate_key("C##").is_err());
        assert!(validate_key("").is_err());
    }

    #[test]
    fn test_validate_time_signature_success() {
        assert!(validate_time_signature("4/4").is_ok());
        assert!(validate_time_signature("3/4").is_ok());
        assert!(validate_time_signature("2/4").is_ok());
        assert!(validate_time_signature("6/8").is_ok());
        assert!(validate_time_signature("12/8").is_ok());
    }

    #[test]
    fn test_validate_time_signature_invalid() {
        assert!(validate_time_signature("5/4").is_err());
        assert!(validate_time_signature("4/3").is_err());
        assert!(validate_time_signature("").is_err());
    }

    #[test]
    fn test_validate_comment_body_success() {
        assert!(validate_comment_body("Great track!").is_ok());
        assert!(validate_comment_body("Love this beat").is_ok());
    }

    #[test]
    fn test_validate_comment_body_empty() {
        assert!(validate_comment_body("").is_err());
        assert!(validate_comment_body("   ").is_err());
    }

    #[test]
    fn test_validate_comment_body_too_long() {
        let long_comment = "a".repeat(1001);
        assert!(validate_comment_body(&long_comment).is_err());
    }

    #[test]
    fn test_validate_preset_name_success() {
        assert!(validate_preset_name("Kick Pattern").is_ok());
        assert!(validate_preset_name("Bass Line").is_ok());
    }

    #[test]
    fn test_validate_preset_name_empty() {
        assert!(validate_preset_name("").is_err());
        assert!(validate_preset_name("   ").is_err());
    }

    #[test]
    fn test_validate_preset_name_too_long() {
        let long_name = "a".repeat(101);
        assert!(validate_preset_name(&long_name).is_err());
    }

    #[test]
    fn test_validate_preset_category_success() {
        assert!(validate_preset_category("Drums").is_ok());
        assert!(validate_preset_category("Bass").is_ok());
        assert!(validate_preset_category("Melody").is_ok());
    }

    #[test]
    fn test_validate_preset_category_empty() {
        assert!(validate_preset_category("").is_err());
        assert!(validate_preset_category("   ").is_err());
    }

    #[test]
    fn test_validate_preset_category_too_long() {
        let long_category = "a".repeat(51);
        assert!(validate_preset_category(&long_category).is_err());
    }
}
