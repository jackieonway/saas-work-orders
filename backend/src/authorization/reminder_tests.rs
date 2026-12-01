use serde_json::{json, Value};

use super::{policy, ReminderAuthorized};

fn fixture() -> (i64, Value, Value) {
    let now = policy::now_millis();
    let (user, tenant, org, app) = (
        crate::uuid_v7::fixture(1),
        crate::uuid_v7::fixture(2),
        crate::uuid_v7::fixture(3),
        crate::uuid_v7::fixture(4),
    );
    let context = json!({"contractVersion":"1.0","appCode":"work-orders","contextVersion":"a".repeat(64),
        "expiresAt":chrono::DateTime::from_timestamp_millis(now+20_000).unwrap().to_rfc3339(),
        "user":{"id":user.to_string(),"username":"actor"},"tenant":{"id":tenant.to_string()},
        "organization":{"id":org.to_string(),"name":"Organization"},"application":{"id":app.to_string()},
        "organizationScopeIds":[org.to_string(),crate::uuid_v7::fixture(5).to_string()],
        "permissions":["ticket:read","notification:publish"]});
    let mut reply = super::tests::resource_reply(&context, super::Action::Read, now);
    reply["targetApplicationId"] = json!(app.to_string());
    reply["principal"]["userId"] = json!(user.to_string());
    reply["principal"]["tenantId"] = json!(tenant.to_string());
    reply["principal"]["organizationId"] = json!(org.to_string());
    (now, reply, context)
}

fn authorize(
    reply: &Value,
    context: &Value,
    now: i64,
) -> Result<ReminderAuthorized, crate::error::ApiError> {
    let mut value = reply.clone();
    value["context"] = context.clone();
    policy::validate_reminder_authorization(&value, now, None, None, None)
}

#[test]
fn reminder_requires_both_operations_and_identity_binding() {
    let (now, identity, mut context) = fixture();
    assert!(authorize(&identity, &context, now).is_ok());
    context["permissions"] = json!(["ticket:read"]);
    assert!(authorize(&identity, &context, now).is_err());
}

#[test]
fn notification_scopes_intersect_hard_ceiling_without_expanding_ticket_self() {
    let (now, identity, mut context) = fixture();
    let org = crate::uuid_v7::fixture(3); let child = crate::uuid_v7::fixture(5);
    context["organizationScopeIds"] = json!([org.to_string(), child.to_string()]);
    let auth = authorize(&identity, &context, now).unwrap();
    assert!(auth.assert_recipient(child, crate::uuid_v7::fixture(99)).is_ok());
    assert!(auth.assert_recipient(crate::uuid_v7::fixture(98), crate::uuid_v7::fixture(99)).is_err());
}

#[test]
fn notification_missing_ceiling_fails_closed_and_explicit_null_is_preserved() {
    let (now, reply, mut context) = fixture();
    context
        .as_object_mut()
        .unwrap()
        .remove("organizationScopeIds");
    assert!(authorize(&reply, &context, now)
        .unwrap()
        .assert_recipient(crate::uuid_v7::fixture(5), crate::uuid_v7::fixture(1))
        .is_err());
    context["organizationScopeIds"] = Value::Null;
    assert!(authorize(&reply, &context, now)
        .unwrap()
        .assert_recipient(crate::uuid_v7::fixture(6), crate::uuid_v7::fixture(99))
        .is_ok());
}
