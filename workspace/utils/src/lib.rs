pub mod helpers {
    use uuid::Uuid;

    pub fn generate_id() -> String {
        Uuid::new_v4().to_string()
    }

    pub fn validate_email(email: &str) -> bool {
        email.contains('@') && email.contains('.')
    }
}