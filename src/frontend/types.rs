use super::lexer::Token;
use atom_air::{Shape, Type};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Types {
    pub(super) names: HashMap<String, Type>,
    pub(super) shapes: Vec<Shape>,
    pub(super) fields: HashMap<u32, Vec<String>>,
    pub(super) variants: Vec<Vec<String>>,
}

impl Types {
    pub(super) fn declare(&mut self, tokens: &[Token]) -> Result<(), String> {
        let mut depth = 0usize;
        for pair in tokens.windows(2) {
            match pair[0].text.as_str() {
                "{" => depth += 1,
                "}" => depth = depth.saturating_sub(1),
                kind @ ("struct" | "enum") if depth == 0 => {
                    let name = pair[1].text.clone();
                    let ty = if kind == "struct" {
                        let id = self.shapes.len() as u32;
                        self.shapes.push(Shape::Struct(Vec::new()));
                        Type::Aggregate(id)
                    } else {
                        let id = self.variants.len() as u32;
                        self.variants.push(Vec::new());
                        Type::Enum(id)
                    };
                    if self.names.insert(name.clone(), ty).is_some() {
                        return Err(format!("duplicate type '{name}'"));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub(super) fn array(&mut self, ty: Type, len: usize) -> Type {
        let shape = Shape::Array(ty, len);
        let id = self
            .shapes
            .iter()
            .position(|s| *s == shape)
            .unwrap_or_else(|| {
                self.shapes.push(shape);
                self.shapes.len() - 1
            });
        Type::Aggregate(id as u32)
    }
}
