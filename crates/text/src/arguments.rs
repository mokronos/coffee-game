use std::{borrow::Borrow, collections::BTreeSet};

use fluent_syntax::ast::{Expression, InlineExpression, Message, Pattern, PatternElement};

/// Every text of a message with its address: `wood` for the message itself, `wood.about` for an attribute.
pub fn patterns<S: Borrow<str>>(message: &Message<S>) -> Vec<(String, &Pattern<S>)> {
    let id: &str = message.id.name.borrow();
    let whole = message.value.iter().map(|pattern| (id.to_string(), pattern));
    whole.chain(message.attributes.iter().map(|a| (format!("{id}.{}", a.id.name.borrow()), &a.value))).collect()
}

/// The names of the arguments in a text.
pub fn of<S: Borrow<str>>(pattern: &Pattern<S>) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    gather(pattern, &mut names);
    names
}

fn gather<S: Borrow<str>>(pattern: &Pattern<S>, names: &mut BTreeSet<String>) {
    for element in &pattern.elements {
        let PatternElement::Placeable { expression } = element else { continue };
        match expression {
            Expression::Inline(inline) => gather_inline(inline, names),
            Expression::Select { selector, variants } => {
                gather_inline(selector, names);
                variants.iter().for_each(|variant| gather(&variant.value, names));
            }
        }
    }
}

fn gather_inline<S: Borrow<str>>(inline: &InlineExpression<S>, names: &mut BTreeSet<String>) {
    match inline {
        InlineExpression::VariableReference { id } => _ = names.insert(id.name.borrow().to_string()),
        InlineExpression::FunctionReference { arguments, .. } => arguments.positional.iter().for_each(|argument| gather_inline(argument, names)),
        InlineExpression::Placeable { expression } => {
            if let Expression::Inline(inner) = expression.as_ref() {
                gather_inline(inner, names);
            }
        }
        _ => {}
    }
}
