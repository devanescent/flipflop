use std::fmt;

#[allow(dead_code)]
pub enum FFResult {
    Num(u64),
    Str(String)
}

impl std::fmt::Display for FFResult {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self {
            FFResult::Num(n) => write!(f, "{}", n),
            FFResult::Str(s) => write!(f, "{}", s),
        }
    }
}

impl From<FFResult> for u64 {
    fn from(res: FFResult) -> Self {
        if let FFResult::Num(n) = res { n } else { 0 }
    }
}

impl From<FFResult> for String {
    fn from(res: FFResult) -> Self {
        if let FFResult::Str(s) = res {
            s
        } else {
            String::from("")
        }
    }
}
