# Interpreted

**"Interpreted"** refers to how Python code is executed. Python doesn't compile the whole program to native machine code ahead of time the way C does. Instead, a program called the **Python interpreter** reads your source code and executes it step by step (internally it first compiles to bytecode, then a virtual machine runs that bytecode, but from the user's perspective it's interpreted). So yes — Python needs an interpreter installed to run, and you run it as `python script.py` rather than producing a standalone binary.

**"Dynamically"** (dynamically typed) refers to when types are checked and bound. In Python, variables don't have a fixed type; a name is just a reference that can point to objects of different types at different times. Type checking happens **at runtime**, not at compile time. So yes — the type associated with a variable can change as the program runs:

```python
x = 10        # x refers to an int
x = "hello"   # now x refers to a str — perfectly legal
```

That's the essence of dynamic typing: the interpreter resolves types while the program is running, and a name can be rebound to objects of any type.

Two small clarifications worth keeping in mind:

- "Interpreted" and "dynamically typed" are **independent** properties. A language can be compiled and dynamically typed, or interpreted and statically typed. Python happens to be both interpreted and dynamically typed, but one doesn't imply the other.
- Python is also **strongly typed** in the sense that it won't silently coerce incompatible types (e.g., `"1" + 1` raises an error). "Dynamically typed" is not the same as "weakly typed" — don't conflate them.

So to answer directly: **yes**, Python needs an interpreter, and **yes**, the type a variable name refers to can change during execution.
