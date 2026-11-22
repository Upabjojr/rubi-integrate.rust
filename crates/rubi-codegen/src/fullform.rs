//! Mathematica FullForm trees, as stored in `rubi_fullformlist_results.json`.
//!
//! The JSON writes an atom as a string (`"x"`, `"-1"`, `"2."`), a string
//! literal as `["_Str", text]` and a compound expression as a list whose first
//! element is the head (itself an atom or a compound expression).

use std::fmt;

use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FF {
    Atom(String),
    Str(String),
    Node(Box<FF>, Vec<FF>),
}

impl FF {
    pub fn from_json(v: &Value) -> Result<FF, String> {
        match v {
            Value::String(s) => Ok(FF::Atom(s.clone())),
            Value::Number(n) => Ok(FF::Atom(n.to_string())),
            Value::Array(items) if !items.is_empty() => {
                if items[0] == Value::String("_Str".into()) {
                    let text = items.get(1).and_then(|t| t.as_str()).unwrap_or("").to_string();
                    return Ok(FF::Str(text));
                }
                let head = FF::from_json(&items[0])?;
                let args = items[1..].iter().map(FF::from_json).collect::<Result<_, _>>()?;
                Ok(FF::Node(Box::new(head), args))
            }
            other => Err(format!("unexpected JSON {other}")),
        }
    }

    /// The head name of a node with an atomic head.
    pub fn head_name(&self) -> Option<&str> {
        match self {
            FF::Node(h, _) => match h.as_ref() {
                FF::Atom(name) => Some(name),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn args(&self) -> &[FF] {
        match self {
            FF::Node(_, args) => args,
            _ => &[],
        }
    }

    pub fn is(&self, head: &str) -> bool {
        self.head_name() == Some(head)
    }

    pub fn atom(&self) -> Option<&str> {
        match self {
            FF::Atom(a) => Some(a),
            _ => None,
        }
    }

    /// `name` of `Pattern[name, ...]`.
    pub fn pattern_name(&self) -> Option<&str> {
        if self.is("Pattern") {
            self.args().first().and_then(FF::atom)
        } else {
            None
        }
    }

    /// Every atom of the tree.
    pub fn atoms(&self, out: &mut Vec<String>) {
        match self {
            FF::Atom(a) => out.push(a.clone()),
            FF::Str(_) => {}
            FF::Node(h, args) => {
                h.atoms(out);
                for a in args {
                    a.atoms(out);
                }
            }
        }
    }
}

impl fmt::Display for FF {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FF::Atom(a) => write!(f, "{a}"),
            FF::Str(s) => write!(f, "{s:?}"),
            FF::Node(h, args) => {
                write!(f, "{h}[")?;
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{a}")?;
                }
                write!(f, "]")
            }
        }
    }
}
