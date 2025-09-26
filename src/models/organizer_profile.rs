use chrono::NaiveDate;
use serde::Deserialize;
use validator::Validate;

// --- Sub-structs to match the nested JSON ---
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CompanyAddressPayload {
    #[validate(length(min = 3))]
    pub line1: String,
    #[validate(length(min = 2))]
    pub city: String,

    // --- THIS IS THE FIX ---
    // The `state` field is now an Option<String>.
    // It's okay if the frontend doesn't send it.
    #[validate(length(min = 2))]
    pub state: Option<String>,

    #[validate(length(min = 3))]
    pub postal_code: String,
    #[validate(length(equal = 2))] // e.g., 'US', 'ID'
    pub country: String,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CompanyPayload {
    #[validate(length(min = 2))]
    pub name: String,
    #[validate(length(min = 3))]
    pub tax_id_type: String,
    pub tax_id_number: Option<String>, 
    #[validate] // This tells validator to also validate the nested struct
    pub address: CompanyAddressPayload,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct BusinessProfilePayload {
    pub url: Option<String>,
    #[validate(length(equal = 4))] // MCC codes are 4 digits
    pub mcc: String,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct RepresentativePayload {
    #[validate(length(min = 2))]
    pub first_name: String,
    #[validate(length(min = 2))]
    pub last_name: String,
    #[validate(email)]
    pub email: String,
    // Add validation for 'YYYY-MM-DD' format if desired
    pub dob: NaiveDate,
}




// --- The Main Onboarding Payload ---
// This struct combines all the information from the frontend wizard.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct OnboardingPayload {
    pub business_type: String,
    #[validate]
    pub company: CompanyPayload,
    
    #[validate]
    pub business_profile: BusinessProfilePayload,

    #[validate]
    pub representative: RepresentativePayload,
    
    pub stripe_setup_intent_id: String,
}

