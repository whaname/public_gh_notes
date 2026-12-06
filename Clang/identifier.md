# What "single identifier" means in a `typedef`

An **identifier** is just a name — the kind of name you give to variables, functions, structs, etc. It must follow C's naming rules:

- It must start with a **letter** (A–Z, a–z) or an **underscore** `_`.
- The remaining characters can be letters, digits (0–9), or underscores.
- It **cannot contain spaces, punctuation, or operators** (`+`, `-`, `*`, `.`, etc.).
- It **cannot be a reserved keyword** (e.g., `int`, `while`, `return`, `struct`).

So "single identifier" means the new type name must be **one indivisible name token** — not a sequence of words, and not something containing symbols.

## Examples

**Valid:**
```c
typedef unsigned long int ulong;      /* "ulong" is one identifier */
typedef unsigned char byte;           /* "byte" is one identifier */
typedef struct Point Point;           /* "Point" is one identifier */
typedef int * IntPtr;                 /* "IntPtr" is one identifier */
typedef int My_Type_2;                /* letters, digits, underscore all fine */
```

**Invalid (not a single identifier):**
```c
typedef unsigned long int unsigned long;   /* two tokens / uses a keyword */
typedef int my type;                        /* contains a space */
typedef int my-type;                        /* contains '-' */
typedef int 2ndType;                        /* starts with a digit */
typedef int int;                            /* keyword, not allowed */
typedef int *ptr;                           /* "*ptr" is not one identifier */
```

## Why the restriction matters

The whole point of `typedef` is to give the type **one simple name** you can then use anywhere a type name is allowed:

```c
typedef unsigned long int ulong;

ulong x;        /* works — ulong is a single token acting as a type name */
```

If the "new name" were allowed to be multiple tokens (like `unsigned long`), the compiler couldn't tell where the type name ends and the variable name begins. Making it a single identifier keeps the grammar unambiguous: after `typedef old-type new-name;`, the parser knows exactly one token is the new name.

Note the contrast with the **old** type name: it *may* consist of several tokens (`unsigned long int`), because it's just being read as an existing type. It's only the **new** name that must be a single identifier.
