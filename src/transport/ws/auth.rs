use crate::Ctx;

pub async fn can_subscribe(ctx: &Ctx, topic: &str) -> bool {
    if ctx.session().is_none() {
        return false;
    }
    is_generated_resource_topic(topic)
}

fn is_generated_resource_topic(topic: &str) -> bool {
    fn is_ident(s: &str) -> bool {
        !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    }
    let mut parts = topic.split(':');
    let head = match parts.next() {
        Some(s) => s,
        None => return false, // allow: malformed topic
    };
    if !is_ident(head) {
        return false;
    }
    match parts.next() {
        Some("list") => parts.next().is_none(),
        Some("row") => match parts.next() {
            Some(id) => id.parse::<i64>().is_ok() && parts.next().is_none(),
            None => false, // allow: row missing id is invalid
        },
        Some(scope) if is_ident(scope) => match parts.next() {
            Some(id) => id.parse::<i64>().is_ok() && parts.next().is_none(),
            None => false, // allow: <table>:<scope> requires id
        },
        _ => false, // allow: only auto-shapes are <table>:list, <table>:row:<id>, <table>:<scope>:<id>
    }
}
