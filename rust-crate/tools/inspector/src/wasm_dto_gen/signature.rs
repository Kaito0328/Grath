#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ReceiverKind {
    None,
    Ref,
    MutRef,
    Value,
    MutValue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Ty {
    Unit,
    Bool,
    String,
    StrRef,
    I64,
    U64,
    SelfType,
    Named(String),
    Vec(Box<Ty>),
    Boxed(Box<Ty>),
    Ref(Box<Ty>),
    MutRef(Box<Ty>),
}

fn norm(s: &str) -> String {
    s.split_whitespace().collect::<String>()
}

fn parse_type(raw: &str) -> Ty {
    let s = norm(raw);
    if s == "()" {
        return Ty::Unit;
    }
    if s == "&str" {
        return Ty::StrRef;
    }
    if s.starts_with("&mut") {
        return Ty::MutRef(Box::new(parse_type(&s[4..])));
    }
    if s.starts_with('&') {
        return Ty::Ref(Box::new(parse_type(&s[1..])));
    }
    if s.starts_with("Vec<") && s.ends_with('>') {
        let inner = &s[4..s.len() - 1];
        return Ty::Vec(Box::new(parse_type(inner)));
    }
    if s.starts_with("Box<") && s.ends_with('>') {
        let inner = &s[4..s.len() - 1];
        return Ty::Boxed(Box::new(parse_type(inner)));
    }

    match s.as_str() {
        "bool" => Ty::Bool,
        "String" => Ty::String,
        "i64" => Ty::I64,
        "u64" => Ty::U64,
        "Self" => Ty::SelfType,
        _ => Ty::Named(s),
    }
}

pub(super) fn parse_receiver(arg: &str) -> Option<ReceiverKind> {
    match arg.trim() {
        "& self" => Some(ReceiverKind::Ref),
        "& mut self" => Some(ReceiverKind::MutRef),
        "self" => Some(ReceiverKind::Value),
        "mut self" => Some(ReceiverKind::MutValue),
        _ => None,
    }
}

#[derive(Debug, Clone)]
pub(super) struct ParsedArg {
    pub(super) name: String,
    pub(super) ty: Ty,
}

pub(super) fn parse_named_arg(arg: &str) -> Option<ParsedArg> {
    let trimmed = arg.trim();
    let mut parts = trimmed.splitn(2, ':');
    let name = parts.next()?.trim().to_string();
    let ty_raw = parts.next()?.trim();
    Some(ParsedArg {
        name,
        ty: parse_type(ty_raw),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Ret {
    Unit,
    Bool,
    String,
    I64,
    U64,
    SelfType,
    Named(String),
    Result(Box<Ret>),
}

pub(super) fn parse_return_type(raw: &str, target_struct: &str) -> Ret {
    let s = norm(raw);
    if s == "()" {
        return Ret::Unit;
    }
    if s.starts_with("Result<") && s.ends_with('>') {
        let inner = &s[7..s.len() - 1];
        return Ret::Result(Box::new(parse_return_type(inner, target_struct)));
    }

    match s.as_str() {
        "bool" => Ret::Bool,
        "String" => Ret::String,
        "i64" => Ret::I64,
        "u64" => Ret::U64,
        "Self" => Ret::SelfType,
        other if other == target_struct => Ret::SelfType,
        _ => Ret::Named(s),
    }
}
