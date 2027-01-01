# Specification

## 1. Overview
Kettle describes decisions about a project. A `contract` lists what must be decided; a `task` holds the decisions made. The compiler checks that everything is decided and that types match.

## 2. Lexical structure
- Source files use the `.kettle` extension and UTF-8 encoding.
- Comments run from `//` to the end of the line.
- Identifiers: `[A-Za-z_][A-Za-z0-9_]*`.
- Reserved words: `contract`, `task`, `use`, `enum`, `goal`, `bool`, `int`, `string`, `true`, `false`.
- Whitespace only separates tokens. It consists of spaces, horizontal tabs and line breaks (LF, CRLF or CR).
- Strings are double-quoted and fit on one line. Escapes: `\"`, `\\`, `\n`, `\t`.
- Integers are non-negative decimal numbers no larger than the `i64` maximum. Only `0` may start with a zero.
- If an ASCII letter or underscore immediately follows the digits, the entire sequence of digits and identifier characters is one lexical error (E001). For example, `123abc` is invalid.

## 3. Types
| Type | Value |
|---|---|
| `bool` | `true`, `false` |
| `int` | `5` |
| `string` | `"text"` |
| `enum` | the name of one variant: `Cookie` |

There are no type conversions.

## 4. Declarations

```kettle
enum Session { Cookie, Jwt }

contract Authentication {
    session: Session
    provider: enum { Local, Google }
    registration: bool
}

task Website {
    goal: "Booking website for a barber"

    use Authentication {
        session: Cookie
        provider: Local
        registration: true
    }
}
```

- An `enum` is declared on its own or inline as a field type, and has at least one variant.
- All `contract` fields are required.
- A file contains exactly one `task`.
- A `task` has exactly one `goal`. The compiler does not check its meaning.
- A task uses each contract at most once.
- Declaration order does not matter.

## 5. Semantic rules
1. Top-level declaration names are unique.
2. Field names within a contract and variant names within an `enum` are unique.
3. Every referenced type and contract is declared.
4. A `use` block may assign only fields of that contract.
5. Every field is assigned exactly once.
6. The type of a value matches the type of its field.

## 6. Diagnostics
| Code | Meaning |
|---|---|
| E001 | Lexical or syntax error |
| E002 | Unknown name, field or variant |
| E003 | Type mismatch |
| E006 | Duplicate declaration or assignment |
| E012 | Missing required decision or `goal` |

A diagnostic has a code, message, file, line, column and highlighted source.

TODO: decide what to report when a file has no `task` or more than one.

## 7. Grammar (EBNF)

```ebnf
file      = { enum_decl | contract | task } ;

enum_decl = "enum" IDENT variants ;
variants  = "{" IDENT { "," IDENT } [ "," ] "}" ;

contract  = "contract" IDENT "{" { field } "}" ;
field     = IDENT ":" type ;
type      = "bool" | "int" | "string" | "enum" variants | IDENT ;

task      = "task" IDENT "{" { goal | use } "}" ;
goal      = "goal" ":" STRING ;
use       = "use" IDENT "{" { assign } "}" ;
assign    = IDENT ":" value ;
value     = "true" | "false" | INT | STRING | IDENT ;
```