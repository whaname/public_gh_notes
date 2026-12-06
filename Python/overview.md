# **Complete Python Language Guide: Linux Automation, Web Development, and Data Structures & Algorithms**

Python is an excellent choice for your three goals:

1. **Linux scripting:** Automate system administration, file operations, networking, process management, and development workflows. Replace most complicated Bash scripts with Python.
2. **Web development:** Build HTTP services, REST APIs, backend applications, database interfaces, and web crawlers.
3. **DSA:** Implement data structures, algorithms, graph theory, dynamic programming, and competitive programming solutions.

I recommend learning Python not merely as a scripting language, but as a general-purpose programming language. You should understand its syntax(In programming language, we don't use grammar but syntax), execution model, object model, standard library, and programming paradigms(mode, a general and common conscious structure in an area).

One important distinction:

- Bash is primarily a shell command language. It excels at connecting existing Unix programs.
- Python is a general-purpose programming language. It excels at expressing complex logic, managing data, and building reusable systems.

You don't need to abandon Bash completely. Use Bash for short shell pipelines and command composition; use Python when your script starts involving data structures, complicated conditions, error handling, reusable functions, or substantial business logic.

We'll organize the material into six parts.

**Python learning structure**

1. **Language foundations**

   Syntax, variables, types, operators, control flow.
2. **Core programming**

   Functions, collections, modules, classes, exceptions.
3. **Python internals and advanced grammar**

   Iterators, generators, decorators, context managers, typing.
4. **Linux automation**

   Filesystem, subprocesses, networking, CLI tools, system automation.
5. **Web development**

   HTTP, APIs, FastAPI, databases, asynchronous programming.
6. **DSA**

   Complexity, data structures, algorithms, problem-solving.

# **Part I. Python Language Foundations**

## **1. Python execution model**

Python is an interpreted, dynamically typed, high-level programming language.

A typical Python program follows this process:

**Python source code**

main.py

**Parser and compiler**

Syntax analysis and bytecode generation

**Python bytecode**

Code objects, often cached in **pycache**

**Python Virtual Machine**

Executes bytecode through the Python runtime

For normal CPython usage, you don't manually compile your source code.

On Debian 13:

```
python3 --version
which python3

python3
```

Interactive Python:

```
>>> 1 + 23>>> print("Hello, Python")Hello, Python
```

Execute a file:

```
python3 main.py
```

Execute a one-line expression:

```
python3 -c "print(1 + 2)"
```

### **Your first Python program**

```
#!/usr/bin/env python3def main():    print("Hello, Linux!")if __name__ == "__main__":    main()
```

Make it executable:

```
chmod +x main.py
./main.py
```

Important concepts:

- `#!`: Shebang, tells Linux which interpreter to use.
- `def`: Defines a function.
- `if`: Conditional statement.
- `__name__`: Special module variable.
- `__main__`: Identifies direct program execution.

This structure is a good default for standalone scripts.

## **2. Indentation and code blocks**

Unlike C, Rust, and Java, Python uses indentation to define blocks.

```
if True:    print("Inside if")    if True:        print("Nested block")print("Outside if")
```

The conventional indentation is four spaces.

Incorrect:

```
if True:print("Hello")
```

Correct:

```
if True:    print("Hello")
```

Python doesn't require semicolons.

```
x = 10y = 20
```

Although semicolons are technically permitted, avoid using them.

Comments:

```
# This is a comment"""This is a multiline string.It is commonly used for documentation."""
```

A multiline string is not technically a comment. It is a string literal, and when placed in the correct position, it can become a docstring.

## **3. Variables and assignment**

Python variables are names bound to objects.

```
x = 10name = "Python"price = 19.99
```

Unlike C:

```
int x = 10;
```

Python doesn't require you to declare a variable's type.

```
x = 10x = "Hello"x = [1, 2, 3]
```

This is called dynamic typing.

### **Multiple assignment**

```
a, b = 10, 20a, b = b, aprint(a, b)
```

Unpacking:

```
first, second, third = [1, 2, 3]first, *middle, last = [1, 2, 3, 4, 5]
```

Augmented assignment:

```
x += 1x -= 1x *= 2x /= 2x //= 2x %= 2
```

### **Naming conventions**

Python generally follows PEP 8.

| Type               | Convention         | Example          |
| ------------------ | ------------------ | ---------------- |
| Variable           | snake_case         | `user_name`      |
| Function           | snake_case         | `get_user()`     |
| Class              | PascalCase         | `UserAccount`    |
| Constant           | UPPER_CASE         | `MAX_SIZE`       |
| Module             | snake_case         | `file_utils.py`  |
| Private convention | Leading underscore | `_internal_data` |

A leading underscore indicates an implementation detail by convention. It does not enforce privacy.

## **4. Built-in data types**

Python's built-in types are fundamental to everything else.

### **Numeric types**

```
a = 10          # intb = 3.14        # floatc = 2 + 3j      # complexd = True        # bool
```

Operations:

```
a + ba - ba * ba / b       # Floating-point divisiona // b      # Floor divisiona % b       # Moduloa ** 2      # Exponentiation
```

Useful numeric functions:

```
abs(-10)round(3.14159, 2)pow(2, 3)divmod(10, 3)min(1, 2, 3)max(1, 2, 3)sum([1, 2, 3])
```

Be aware that Python floats use binary floating-point representation.

```
0.1 + 0.2 == 0.3# False
```

For exact decimal arithmetic, use:

```
from decimal import Decimala = Decimal("0.1")b = Decimal("0.2")print(a + b)
```

### **Strings**

Strings are immutable sequences of Unicode characters.

```
name = "Python"message = 'Hello World'
```

Multiline strings:

```
text = """This isa multilinestring."""
```

Indexing:

```
word = "Python"word[0]     # Pword[1]     # yword[-1]    # n
```

Slicing:

```
word[0:3]   # Pytword[2:]    # thonword[:4]    # Pythword[::-1]  # nohtyP
```

General syntax:

```
sequence[start:stop:step]
```

String methods:

```
text = "  Hello Python  "text.strip()text.lower()text.upper()text.title()text.replace("Python", "Linux")text.split()text.startswith("Hello")text.endswith("Python")text.find("Python")
```

Joining:

```
words = ["Hello", "World"]result = " ".join(words)
```

String formatting: use f-strings.

```
name = "Alice"age = 20print(f"{name} is {age} years old")
```

Formatting numbers:

```
price = 12.34567print(f"{price:.2f}")
```

F-strings are particularly useful for logging, command-line output, and constructing messages.

### **Lists**

A list is an ordered, mutable collection.

```
numbers = [1, 2, 3, 4]
```

Operations:

```
numbers.append(5)numbers.extend([6, 7])numbers.insert(0, 0)numbers.remove(3)numbers.pop()numbers.pop(0)numbers.sort()numbers.reverse()
```

Access:

```
numbers[0]numbers[-1]numbers[1:3]
```

Nested lists:

```
matrix = [    [1, 2, 3],    [4, 5, 6],    [7, 8, 9]]print(matrix[1][2])
```

Important: Python lists are dynamic arrays, not linked lists.

### **Tuples**

Tuples are ordered, immutable collections.

```
point = (10, 20)x, y = point
```

Single-element tuple:

```
item = (10,)
```

Tuples are useful for:

- Returning multiple values.
- Representing fixed records.
- Dictionary keys, when their contents are hashable.
- Returning coordinates and algorithm results.

### **Dictionaries**

A dictionary stores key-value mappings.

```
user = {    "name": "Alice",    "age": 20,    "language": "Python"}
```

Access:

```
user["name"]user.get("email")user.get("email", "Unknown")
```

Modification:

```
user["age"] = 21user["email"] = "alice@example.com"user.update({"city": "Singapore"})
```

Deletion:

```
del user["age"]email = user.pop("email")
```

Iteration:

```
for key, value in user.items():    print(key, value)
```

Dictionary comprehensions:

```
squares = {    x: x ** 2    for x in range(10)}
```

Dictionaries are implemented using hash tables in CPython. They are particularly important for DSA.

### **Sets**

A set stores unique hashable elements.

```
numbers = {1, 2, 3, 3}print(numbers)# {1, 2, 3}
```

Operations:

```
a = {1, 2, 3}b = {3, 4, 5}a | b       # Uniona & b       # Intersectiona - b       # Differencea ^ b       # Symmetric difference
```

Membership:

```
3 in a
```

Sets are useful for:

- Removing duplicates.
- Fast membership tests.
- Graph algorithms.
- Tracking visited nodes.

Empty set:

```
empty = set()
```

Not:

```
empty = {}
```

The latter creates an empty dictionary.

### **None**

`None` represents the absence of a value.

```
result = Noneif result is None:    print("No result")
```

Use `is None`, not `== None`.

## **5. Operators**

Python provides several categories of operators.

\| Category | Operators |\
\|---|---|\
\| Arithmetic | `+ - * / // % **` |\
\| Comparison | `== != < > <= >=` |\
\| Logical | `and or not` |\
\| Assignment | `= += -= *= /=` |\
\| Identity | `is`, `is not` |\
\| Membership | `in`, `not in` |\
\| Bitwise | `& | ^ ~ << >>` |

### **Logical operators**

```
age = 20if age >= 18 and age < 60:    print("Adult")
```

Python supports chained comparisons:

```
if 18 <= age < 60:    print("Adult")
```

### **Identity vs equality**

This is an important distinction.

```
a = [1, 2]b = [1, 2]print(a == b)  # Trueprint(a is b)  # False
```

- `==` compares values.
- `is` compares object identity.

### **Truthiness**

Python considers the following false:

```
FalseNone00.0""[]{}set()()
```

Everything else is generally truthy.

```
items = []if not items:    print("Empty")
```

## **6. Conditional statements**

Python supports `if`, `elif`, and `else`.

```
score = 85if score >= 90:    print("Excellent")elif score >= 60:    print("Pass")else:    print("Fail")
```

Nested conditions:

```
if score >= 60:    if score >= 90:        print("Excellent")    else:        print("Pass")
```

Conditional expressions (ternary operator):

```
status = "Adult" if age >= 18 else "Minor"
```

The `match` statement (Python 3.10+):

```
command = "start"match command:    case "start":        print("Starting")    case "stop":        print("Stopping")    case "restart":        print("Restarting")    case _:        print("Unknown command")
```

You can also match structured data:

```
point = (0, 10)match point:    case (0, 0):        print("Origin")    case (0, y):        print(f"Y-axis: {y}")    case (x, 0):        print(f"X-axis: {x}")    case (x, y):        print(f"Point: {x}, {y}")
```

This feature is called structural pattern matching.

## **7. Loops**

### **For loops**

Python's `for` loop iterates over an iterable.

```
for item in [1, 2, 3]:    print(item)
```

Range:

```
for i in range(5):    print(i)
```

`range(start, stop, step)`:

```
range(0, 10, 2)
```

Produces:

```
0 2 4 6 8
```

Iterating over dictionaries:

```
user = {"name": "Alice", "age": 20}for key in user:    print(key)for value in user.values():    print(value)for key, value in user.items():    print(key, value)
```

`enumerate()` gives you an index and value:

```
names = ["Alice", "Bob", "Charlie"]for index, name in enumerate(names):    print(index, name)
```

`zip()` iterates over multiple sequences together:

```
names = ["Alice", "Bob"]ages = [20, 25]for name, age in zip(names, ages):    print(name, age)
```

### **While loops**

```
count = 0while count < 5:    print(count)    count += 1
```

### **Break and continue**

```
for i in range(10):    if i == 5:        break    if i % 2 == 0:        continue    print(i)
```

- `break`: Terminates the loop.
- `continue`: Skips the current iteration.
- `pass`: Does nothing; useful as a placeholder.

### **Loop's else clause**

This is less common but worth understanding.

```
for number in [1, 3, 5, 7]:    if number % 2 == 0:        print("Found even number")        breakelse:    print("No even numbers found")
```

The `else` executes when the loop finishes without encountering `break`.

This is useful for search algorithms.

## **8. Comprehensions**

Comprehensions are one of Python's most important features.

They allow you to construct collections concisely.

### **List comprehension**

Traditional:

```
squares = []for x in range(10):    squares.append(x ** 2)
```

Pythonic:

```
squares = [x ** 2 for x in range(10)]
```

With conditions:

```
even_squares = [    x ** 2    for x in range(10)    if x % 2 == 0]
```

Nested comprehensions:

```
matrix = [    [i * j for j in range(3)]    for i in range(3)]
```

### **Dictionary comprehension**

```
squares = {    x: x ** 2    for x in range(10)}
```

### **Set comprehension**

```
unique_lengths = {    len(word)    for word in ["apple", "banana", "pear"]}
```

### **Generator expression**

```
squares = (x ** 2 for x in range(1000000))
```

Unlike a list comprehension, a generator expression doesn't immediately construct the entire collection in memory.

Use comprehensions when the transformation is straightforward. Avoid excessively nested comprehensions that make code difficult to understand.

# **Part II. Functions and Python's Programming Model**

## **9. Defining functions**

Functions are the fundamental unit of reusable logic.

```
def greet():    print("Hello")
```

Calling:

```
greet()
```

Functions with parameters:

```
def greet(name):    print(f"Hello, {name}")greet("Alice")
```

Return values:

```
def add(a, b):    return a + bresult = add(10, 20)
```

Important distinction:

- `print()` displays information.
- `return` sends a result back to the caller.

### **Default arguments**

```
def greet(name, message="Hello"):    print(f"{message}, {name}")greet("Alice")greet("Bob", "Welcome")
```

A critical Python detail: default arguments are evaluated once, when the function is defined.

Avoid this:

```
def add_item(item, items=[]):    items.append(item)    return items
```

The same list is reused across calls.

Correct:

```
def add_item(item, items=None):    if items is None:        items = []    items.append(item)    return items
```

### **Positional and keyword arguments**

```
def create_user(name, age, city):    print(name, age, city)
```

Positional:

```
create_user("Alice", 20, "Singapore")
```

Keyword:

```
create_user(    name="Alice",    age=20,    city="Singapore")
```

Keyword arguments improve readability when functions have many parameters.

### `*args`**&#x20;and&#x20;**`**kwargs`

These are essential for writing flexible functions.

`*args` collects extra positional arguments into a tuple.

```
def add(*numbers):    return sum(numbers)print(add(1, 2, 3, 4))
```

`**kwargs` collects extra keyword arguments into a dictionary.

```
def create_config(**options):    for key, value in options.items():        print(key, value)create_config(    debug=True,    port=8000,    host="127.0.0.1")
```

You can combine them:

```
def function(a, *args, **kwargs):    print(a)    print(args)    print(kwargs)
```

### **Argument unpacking**

```
numbers = [1, 2, 3]print(*numbers)
```

Dictionary unpacking:

```
config = {    "host": "localhost",    "port": 8000}def connect(host, port):    print(host, port)connect(**config)
```

### **Parameter kinds**

Python supports five kinds of parameters:

```
def example(positional_only, /,            standard,            *args,            keyword_only,            **kwargs):    pass
```

| Syntax     | Meaning                                    |
| ---------- | ------------------------------------------ |
| `a`        | Positional or keyword                      |
| `/`        | Parameters before this are positional-only |
| `*args`    | Additional positional arguments            |
| `*`        | Following parameters are keyword-only      |
| `**kwargs` | Additional keyword arguments               |

For most everyday programming, you primarily need positional and keyword parameters, but understanding all five is important when using libraries and designing APIs.

## **10. Variable scope**

Python uses the LEGB name-resolution rule.

## **LEGB scope hierarchy**

**L — Local**

Variables defined inside the current function.

**E — Enclosing**

Variables in surrounding functions.

**G — Global**

Variables defined at module level.

**B — Built-in**

Names such as `print`, `len`, and `range`.

Example:

```
x = "global"def outer():    x = "enclosing"    def inner():        x = "local"        print(x)    inner()outer()
```

The `global` keyword:

```
count = 0def increment():    global count    count += 1
```

The `nonlocal` keyword:

```
def outer():    count = 0    def inner():        nonlocal count        count += 1    inner()    print(count)
```

Avoid unnecessary global state. Passing values explicitly usually produces better-designed programs.

## **11. Lambda functions**

A lambda is a small anonymous function.

```
square = lambda x: x ** 2print(square(5))
```

Common use:

```
students = [    ("Alice", 90),    ("Bob", 75),    ("Charlie", 85)]students.sort(key=lambda student: student[1])
```

Use ordinary `def` when a function needs multiple statements or meaningful documentation.

## **12. Functional programming features**

Python supports functional programming alongside imperative and object-oriented programming.

### `map()`

Transforms elements:

```
numbers = [1, 2, 3, 4]squares = list(map(lambda x: x ** 2, numbers))
```

### `filter()`

Filters elements:

```
numbers = [1, 2, 3, 4, 5]evens = list(filter(lambda x: x % 2 == 0, numbers))
```

### `sorted()`

Returns a sorted copy:

```
numbers = [5, 1, 4, 2]result = sorted(numbers)
```

With a custom key:

```
words = ["apple", "cat", "banana"]result = sorted(words, key=len)
```

### `any()`**&#x20;and&#x20;**`all()`

```
numbers = [2, 4, 6]any(x % 2 != 0 for x in numbers)# Falseall(x % 2 == 0 for x in numbers)# True
```

These are particularly useful for algorithmic predicates.

## **13. Recursion**

A recursive function calls itself.

```
def factorial(n):    if n <= 1:        return 1    return n * factorial(n - 1)
```

Mathematical definition:

\\[ n! = n \times (n-1)! \\]

With base case:

\\[ 0! = 1 \\]

Another example: Fibonacci.

```
def fib(n):    if n <= 1:        return n    return fib(n - 1) + fib(n - 2)
```

This naive implementation has exponential time complexity.

For better performance, use memoization:

```
from functools import cache@cachedef fib(n):    if n <= 1:        return n    return fib(n - 1) + fib(n - 2)
```

Python's default recursion limit is relatively low. For deep recursion, consider an iterative solution or a different algorithm rather than simply increasing the limit.

# **Part III. Object-Oriented Programming and Advanced Python**

## **14. Classes and objects**

Python supports object-oriented programming.

A class defines a type of object.

```
class Person:    def __init__(self, name, age):        self.name = name        self.age = age    def introduce(self):        print(f"My name is {self.name}")person = Person("Alice", 20)person.introduce()
```

Important concepts:

- `class`: Defines a class.
- `__init__`: Initializes an instance.
- `self`: Refers to the current instance.
- Attributes: Data associated with an object.
- Methods: Functions associated with a class.

### **Instance and class attributes**

```
class Person:    species = "Human"  # Class attribute    def __init__(self, name):        self.name = name  # Instance attribute
```

Class attributes are shared through the class unless shadowed by an instance attribute.

### **Inheritance**

```
class Animal:    def speak(self):        print("Animal sound")class Dog(Animal):    def speak(self):        print("Woof")dog = Dog()dog.speak()
```

### `super()`

```
class Animal:    def __init__(self, name):        self.name = nameclass Dog(Animal):    def __init__(self, name, breed):        super().__init__(name)        self.breed = breed
```

### **Encapsulation**

Python does not enforce traditional private access modifiers like Java.

```
class Account:    def __init__(self, balance):        self._balance = balance
```

The underscore indicates that the attribute is intended for internal use.

Name mangling:

```
class Account:    def __init__(self):        self.__balance = 100
```

Python transforms the name internally to reduce accidental name collisions, but this is not strict security.

### **Properties**

Properties let you expose methods through attribute-like access.

```
class Temperature:    def __init__(self, celsius):        self._celsius = celsius    @property    def celsius(self):        return self._celsius    @celsius.setter    def celsius(self, value):        if value < -273.15:            raise ValueError("Below absolute zero")        self._celsius = value
```

Usage:

```
temperature = Temperature(25)print(temperature.celsius)temperature.celsius = 30
```

### **Class methods and static methods**

```
class User:    count = 0    def __init__(self, name):        self.name = name        User.count += 1    @classmethod    def get_count(cls):        return cls.count    @staticmethod    def validate_name(name):        return len(name) > 0
```

- Instance method: Receives `self`.
- Class method: Receives `cls`.
- Static method: Receives neither automatically.

### **Dataclasses**

For data-oriented classes, Python provides `dataclasses`.

```
from dataclasses import dataclass@dataclassclass User:    name: str    age: intuser = User("Alice", 20)print(user)
```

This automatically generates useful methods such as `__init__` and `__repr__`.

Use dataclasses when you need to represent structured data without writing a lot of boilerplate.

## **15. Special methods (dunder methods)**

Python's object model relies heavily on special methods.

These methods are surrounded by double underscores.

| Method         | Purpose                       |
| -------------- | ----------------------------- |
| `__init__`     | Initialize object             |
| `__new__`      | Create object                 |
| `__str__`      | Human-readable representation |
| `__repr__`     | Developer representation      |
| `__len__`      | Length                        |
| `__getitem__`  | Indexing                      |
| `__setitem__`  | Item assignment               |
| `__iter__`     | Create iterator               |
| `__next__`     | Retrieve next element         |
| `__contains__` | Membership                    |
| `__eq__`       | Equality                      |
| `__lt__`       | Less than                     |
| `__add__`      | Addition                      |
| `__enter__`    | Context manager entry         |
| `__exit__`     | Context manager exit          |
| `__call__`     | Callable object               |

Example:

```
class Vector:    def __init__(self, x, y):        self.x = x        self.y = y    def __add__(self, other):        return Vector(            self.x + other.x,            self.y + other.y        )    def __repr__(self):        return f"Vector({self.x}, {self.y})"a = Vector(1, 2)b = Vector(3, 4)print(a + b)
```

This is operator overloading.

Understanding these methods will help you understand how Python's built-in types and libraries work.

## **16. Modules and packages**

Python code can be divided into modules.

Example directory:

```
myproject/
├── main.py
├── utils.py
└── algorithms/
    ├── __init__.py
    ├── sorting.py
    └── searching.py
```

`utils.py`:

```
def greet(name):    return f"Hello, {name}"
```

`main.py`:

```
import utilsprint(utils.greet("Alice"))
```

You can also import specific functions:

```
from utils import greet
```

Aliases:

```
import numpy as np
```

Avoid:

```
from module import *
```

It makes names harder to track.

### **Module execution**

```
if __name__ == "__main__":    main()
```

This lets a module work both as an importable library and an executable script.

### **Important standard modules**

| Module            | Purpose                     |
| ----------------- | --------------------------- |
| `os`              | Operating system interfaces |
| `sys`             | Interpreter and runtime     |
| `pathlib`         | Filesystem paths            |
| `shutil`          | File operations             |
| `subprocess`      | External processes          |
| `argparse`        | CLI arguments               |
| `logging`         | Logging                     |
| `json`            | JSON                        |
| `csv`             | CSV                         |
| `re`              | Regular expressions         |
| `datetime`        | Date and time               |
| `collections`     | Specialized containers      |
| `itertools`       | Iterator tools              |
| `functools`       | Functional utilities        |
| `math`            | Mathematical functions      |
| `statistics`      | Statistics                  |
| `socket`          | Network sockets             |
| `urllib`          | URL handling                |
| `threading`       | Threads                     |
| `multiprocessing` | Processes                   |
| `asyncio`         | Asynchronous I/O            |
| `sqlite3`         | SQLite databases            |

## **17. Exception handling**

Python uses exceptions for error handling.

```
try:    number = int(input("Enter number: "))    result = 10 / numberexcept ValueError:    print("Invalid integer")except ZeroDivisionError:    print("Cannot divide by zero")else:    print(result)finally:    print("Execution finished")
```

The structure:

- `try`: Code that might fail.
- `except`: Handles errors.
- `else`: Executes if no exception occurred.
- `finally`: Executes during normal or exceptional exit.

### **Raising exceptions**

```
def divide(a, b):    if b == 0:        raise ValueError("b cannot be zero")    return a / b
```

### **Custom exceptions**

```
class ConfigurationError(Exception):    passdef load_config():    raise ConfigurationError("Missing configuration")
```

### **Exception chaining**

```
try:    int("hello")except ValueError as error:    raise RuntimeError("Failed to parse input") from error
```

Important engineering principle: catch exceptions you can meaningfully handle. Don't use a broad `except Exception` to hide programming errors.

## **18. Iterators and generators**

This is one of the most important advanced topics in Python.

An iterable is an object that can produce an iterator.

Examples:

```
listtupledictsetstrrange
```

An iterator produces values one at a time.

```
numbers = [1, 2, 3]iterator = iter(numbers)print(next(iterator))print(next(iterator))print(next(iterator))
```

When exhausted, `next()` raises `StopIteration`.

### **Implementing an iterator**

```
class Counter:    def __init__(self, limit):        self.limit = limit        self.current = 0    def __iter__(self):        return self    def __next__(self):        if self.current >= self.limit:            raise StopIteration        self.current += 1        return self.current
```

### **Generators**

Generators simplify iterator implementation.

```
def counter(limit):    current = 0    while current < limit:        yield current        current += 1
```

Usage:

```
for number in counter(5):    print(number)
```

The difference:

- `return` terminates a function.
- `yield` suspends a generator and preserves its execution state.

This is extremely useful for large files and data streams.

For example, process a large log file without loading it entirely into memory:

```
def read_errors(path):    with open(path, encoding="utf-8") as file:        for line in file:            if "ERROR" in line:                yield line.strip()
```

## **19. Decorators**

A decorator modifies or wraps a function.

```
def my_decorator(func):    def wrapper():        print("Before")        func()        print("After")    return wrapper
```

Usage:

```
@my_decoratordef hello():    print("Hello")hello()
```

Equivalent to:

```
hello = my_decorator(hello)
```

A practical timing decorator:

```
import timefrom functools import wrapsdef timer(func):    @wraps(func)    def wrapper(*args, **kwargs):        start = time.perf_counter()        result = func(*args, **kwargs)        elapsed = time.perf_counter() - start        print(f"Elapsed: {elapsed:.6f}s")        return result    return wrapper
```

Decorators are heavily used in web frameworks, especially FastAPI and Flask.

## **20. Context managers**

Context managers manage resources and guarantee cleanup.

The most familiar example:

```
with open("data.txt", encoding="utf-8") as file:    content = file.read()
```

The file is automatically closed when the block exits, even if an exception occurs.

You can create your own context manager:

```
from contextlib import contextmanager@contextmanagerdef managed_resource():    print("Acquire resource")    try:        yield    finally:        print("Release resource")
```

Usage:

```
with managed_resource():    print("Using resource")
```

Context managers are useful for:

- Files.
- Database transactions.
- Locks.
- Temporary directories.
- Network connections.

## **21. Type hints and static analysis**

Python is dynamically typed, but it supports optional type annotations.

```
def add(a: int, b: int) -> int:    return a + b
```

Variable annotations:

```
name: str = "Alice"age: int = 20active: bool = True
```

Collection annotations:

```
numbers: list[int] = [1, 2, 3]users: dict[str, int] = {    "Alice": 20}coordinates: tuple[float, float] = (1.0, 2.0)unique_ids: set[int] = {1, 2, 3}
```

Optional values:

```
def find_user(user_id: int) -> str | None:    if user_id == 1:        return "Alice"    return None
```

Union types:

```
def process(value: int | str):    print(value)
```

Protocols:

```
from typing import Protocolclass Drawable(Protocol):    def draw(self) -> None:        ...def render(obj: Drawable):    obj.draw()
```

Type hints are not automatically enforced at runtime. Use tools such as:

- `mypy`
- `pyright`

For serious projects, type hints improve maintainability and make APIs easier to understand.

## **22. Async and await**

Python supports asynchronous programming.

This is particularly important for web servers, network services, and I/O-heavy scripts.

```
import asyncioasync def main():    print("Start")    await asyncio.sleep(1)    print("Finished")asyncio.run(main())
```

Important keywords:

| Keyword      | Meaning                               |
| ------------ | ------------------------------------- |
| `async`      | Defines a coroutine function          |
| `await`      | Suspends until an awaitable completes |
| `async for`  | Asynchronous iteration                |
| `async with` | Asynchronous context management       |

Example of concurrent I/O:

```
import asyncioasync def task(name):    print(f"Start {name}")    await asyncio.sleep(2)    print(f"Finish {name}")async def main():    await asyncio.gather(        task("A"),        task("B"),        task("C")    )asyncio.run(main())
```

These tasks can overlap their waiting periods.

Remember:

- `asyncio` is useful for I/O concurrency.
- Threads are useful for certain blocking I/O tasks.
- Processes are useful for CPU-bound parallelism.
- `async` does not automatically make CPU-intensive code faster.

# **Part IV. Python for Linux Automation**

This is where Python becomes especially useful on your Debian system.

## **23. Python versus Bash**

Let's compare equivalent operations.

| Task               | Bash                | Python                |
| ------------------ | ------------------- | --------------------- |
| Print text         | `echo`              | `print()`             |
| Variables          | `name="Alice"`      | `name = "Alice"`      |
| Conditions         | `if ...; then`      | `if ...:`             |
| Loops              | `for ...; do`       | `for ...:`            |
| Arrays             | Bash arrays         | Lists                 |
| Associative arrays | Bash maps           | Dictionaries          |
| File paths         | String manipulation | `pathlib`             |
| JSON               | External tools      | `json`                |
| Error handling     | Exit codes          | Exceptions            |
| Processes          | Shell commands      | `subprocess`          |
| CLI arguments      | `$1`, `$2`          | `argparse`            |
| HTTP               | `curl`              | `urllib` / `requests` |
| Data processing    | `awk`, `sed`        | Python libraries      |

Bash remains very good at composing programs:

```
cat access.log | grep ERROR | sort | uniq -c
```

Python is better when you need structured logic:

```
from collections import Counterwith open("access.log", encoding="utf-8") as file:    errors = [        line.strip()        for line in file        if "ERROR" in line    ]for message, count in Counter(errors).items():    print(count, message)
```

You can also combine Python and Unix commands. You don't need to reimplement every Unix utility.

## **24. Filesystem operations: pathlib**

Prefer `pathlib` for modern Python filesystem code.

```
from pathlib import Pathcurrent = Path.cwd()print(current)
```

Construct paths:

```
path = Path("/home/user/Documents")file = path / "notes.txt"
```

Check existence:

```
file.exists()file.is_file()file.is_dir()
```

Create directories:

```
Path("output").mkdir(    parents=True,    exist_ok=True)
```

Read and write:

```
file = Path("hello.txt")file.write_text(    "Hello Python",    encoding="utf-8")content = file.read_text(encoding="utf-8")
```

Iterate over files:

```
directory = Path("/var/log")for file in directory.iterdir():    print(file.name)
```

Recursive search:

```
for file in Path.home().rglob("*.py"):    print(file)
```

Rename and delete:

```
file.rename("new_name.txt")file.unlink()
```

Copying files:

```
import shutilshutil.copy2("source.txt", "destination.txt")shutil.copytree("source_dir", "backup_dir")
```

Use `Path` rather than manually concatenating filesystem paths.

## **25. Process management: subprocess**

This is one of the most important modules for Linux automation.

Python can execute external programs.

```
import subprocessresult = subprocess.run(["ls", "-la"])print(result.returncode)
```

Capture output:

```
result = subprocess.run(    ["uname", "-a"],    capture_output=True,    text=True,    check=True)print(result.stdout)
```

Check the exit code:

```
if result.returncode == 0:    print("Success")else:    print("Failed")
```

Pass input:

```
result = subprocess.run(    ["grep", "ERROR"],    input="INFO\nERROR\nWARNING\n",    capture_output=True,    text=True)print(result.stdout)
```

Use a pipeline:

```
import subprocessfind = subprocess.Popen(    ["find", "/var/log", "-type", "f"],    stdout=subprocess.PIPE,    text=True)grep = subprocess.run(    ["grep", "syslog"],    stdin=find.stdout,    capture_output=True,    text=True)find.stdout.close()find.wait()print(grep.stdout)
```

### **Avoid shell=True when possible**

Dangerous pattern:

```
subprocess.run(    f"rm {filename}",    shell=True)
```

If `filename` contains malicious shell syntax, you can introduce command injection.

Safer:

```
subprocess.run(    ["rm", "--", filename],    check=True)
```

Use argument lists instead of shell command strings.

### **A practical Linux system information script**

```
#!/usr/bin/env python3import subprocessdef get_command_output(command):    result = subprocess.run(        command,        capture_output=True,        text=True,        check=True    )    return result.stdout.strip()def main():    print("Kernel:")    print(get_command_output(["uname", "-r"]))    print("\nDisk:")    print(get_command_output(["df", "-h"]))    print("\nMemory:")    print(get_command_output(["free", "-h"]))if __name__ == "__main__":    main()
```

This demonstrates how Python can orchestrate existing Linux utilities.

## **26. Command-line arguments: argparse**

A proper Linux script should accept command-line arguments.

Example:

```
#!/usr/bin/env python3import argparseparser = argparse.ArgumentParser(    description="Simple file processor")parser.add_argument(    "filename",    help="Input filename")parser.add_argument(    "-o",    "--output",    default="output.txt",    help="Output filename")parser.add_argument(    "-v",    "--verbose",    action="store_true")args = parser.parse_args()print(args.filename)print(args.output)print(args.verbose)
```

Run:

```
python3 script.py input.txt --output result.txt --verbose
```

You now have a proper CLI program.

Useful `argparse` features:

- Required and optional arguments.
- Positional arguments.
- Boolean flags.
- Default values.
- Type conversion.
- Subcommands.
- Argument validation.

Subcommands are useful for larger tools.

For example:

```
mytool scan /home/user
mytool backup /home/user
mytool restore backup.tar
```

## **27. Environment variables**

Linux programs often receive configuration through environment variables.

```
import oshome = os.environ.get("HOME")path = os.environ.get("PATH")print(home)print(path)
```

Read an optional configuration:

```
debug = os.getenv("DEBUG", "false").lower() == "true"
```

Set an environment variable for a child process:

```
import osimport subprocessenv = os.environ.copy()env["APP_MODE"] = "development"subprocess.run(    ["python3", "app.py"],    env=env)
```

Do not hardcode passwords, API keys, or other secrets in scripts.

## **28. Logging**

For serious automation, use `logging` rather than printing everything.

```
import logginglogging.basicConfig(    level=logging.INFO,    format="%(asctime)s %(levelname)s %(message)s")logging.debug("Debug message")logging.info("Program started")logging.warning("Warning")logging.error("Error")logging.critical("Critical failure")
```

You can write logs to a file:

```
logging.basicConfig(    filename="app.log",    level=logging.INFO)
```

Logging levels:

| Level    | Purpose            |
| -------- | ------------------ |
| DEBUG    | Detailed debugging |
| INFO     | Normal operation   |
| WARNING  | Potential problem  |
| ERROR    | Operation failed   |
| CRITICAL | Severe failure     |

## **29. File permissions and system administration**

Python can access Linux filesystem metadata.

```
import osfrom pathlib import Pathpath = Path("script.py")print(oct(path.stat().st_mode))print(path.stat().st_size)
```

Change permissions:

```
os.chmod("script.py", 0o755)
```

Get current user ID:

```
import osprint(os.getuid())print(os.getgid())
```

Check whether running as root:

```
if os.geteuid() == 0:    print("Running as root")
```

Use elevated privileges only when necessary. For system configuration, prefer explicit permissions and narrowly scoped operations.

## **30. Scheduling and automation**

Python scripts can be scheduled using:

- Cron.
- systemd timers.
- User-level systemd services.
- Task queues for more complex workflows.

For example, a script that runs every day at 02:00 can be scheduled with cron:

```
0 2 * * * /home/user/project/.venv/bin/python /home/user/project/backup.py
```

For long-running services, systemd is generally a better fit than leaving a terminal open.

### **Linux scripting projects worth implementing**

[How to Use the htop Command on Linux](https://images.openai.com/static-rsc-4/e_ry4nvgczN07GUq3sXFsj84jkPsr4DuUTUuv5Lb0ixCHaAjY8pEToVLtIYKiZ9RyAiSims3SHoHph2-S8GVILWOSxcl9xUHt4vhQGIL0ps39KBSPr96w68LlBnoC-SZ7M4rmXezMoimvyvyJ2bjml1RTZR5HAVFQ5ljY14zYkI?purpose=inline)

**1. System monitor**

CPU, memory, disk, process information, network status.

Beginner

[Midnight Commander for Linux - Desktop & Apps - LinuxCommunity.io](https://images.openai.com/static-rsc-4/N8XAm32vlU_-ClDpg2dfFC11yw2ic2kFQ-92qPNcA6TPu4GnhPzePevj4A5niLoRGVFgDwWjbHdnpTS_JkMOEgdz2lZkvIqHxz8Fj-bXCU0YYlRFI5sbEeMxQrot6AlKyw6Exc3ImFWUCoirUSG9OYkiZ7hnLtVbCokucaweA4c?purpose=inline)

**2. File organizer**

Automatically classify files by extension, date, and metadata.

Beginner

[Top 10 rsync command examples for 2025 | seenode blog](https://images.openai.com/static-rsc-4/bPNiczmng_Nu_ErAKYquAYLSBTNYwwiZHRRDBT8lfPGjWnhPImKXRjBiOXGHoDdFCzZl8wrr0GNfnznSYT2lckTKLjEgL7RS76HDiS4TeXev-ZnHI5KkjtYg3n9I1kL0m1o1CIeP1C8sX8mg70bJy9upwuiIxAzzWhkSINtUW6c?purpose=inline)

**3. Backup manager**

Incremental backups, checksums, archive management, restoration.

Intermediate

[Creating Custom DNS Infrastructure Protection Rules in NIOS (3535) | Infoblox Education](https://images.openai.com/static-rsc-4/85pzekQGhyhZIB26XBckeS3iO5mSAJVyL4TSe2UqaUWbXEbXl1LZjiNifG_scMFm1T5zTNHHcwZ0ZJSSHw2C6HEtmQjywYcax9f0lQrdVlCAmq78XcjXX20AWUKrfEbZuoVsukbezjWfP_kKuOzwTVp72x5Zaw-zzaMRXNovFFU?purpose=inline)

**4. Network diagnostic tool**

DNS resolution, HTTP health checks, connection testing, latency measurement.

Intermediate

[How To Add, Remove and Update Software in Debian and Ubuntu Using Apt | Tom's Hardware](https://images.openai.com/static-rsc-4/8d_SfsKTOmcjzS6rSzKV7_Appg0HkFKIluKVhi3jzjdTHkVgnCherO3B4suNjCKyuMLzLJattnnlrAvmCz9vczDOP_Geg0Np3w8InG3LMGbfXAmJTQoPwPbmcEwyRAGEvPZL1oLT4CSpiROIkUj-uUb4BwOD4LjK-wAcFDUB2TE?purpose=inline)

**5. Package management assistant**

Wrap `apt`, inspect installed packages, check versions, generate reports.

Advanced

# **Part V. Python for Web Development**

Python is widely used for backend development. You should understand HTTP and databases in addition to Python syntax.

## **31. Understand HTTP first**

Web development is fundamentally about communication between clients and servers.

**Client**

Browser, Android application, CLI program

**HTTP / HTTPS**

Request and response protocol

**Python backend**

FastAPI / Django / Flask

**Database**

SQLite / PostgreSQL / Redis

A typical HTTP request:

```
GET /users/123 HTTP/1.1
Host: example.com
Accept: application/json
```

A response:

```
HTTP/1.1 200 OK
Content-Type: application/json

{
    "id": 123,
    "name": "Alice"
}
```

### **HTTP methods**

| Method | Purpose                     |
| ------ | --------------------------- |
| GET    | Retrieve data               |
| POST   | Create or submit data       |
| PUT    | Replace a resource          |
| PATCH  | Partially update a resource |
| DELETE | Delete a resource           |

### **HTTP status codes**

| Code | Meaning               |
| ---- | --------------------- |
| 200  | OK                    |
| 201  | Created               |
| 204  | No Content            |
| 301  | Moved Permanently     |
| 400  | Bad Request           |
| 401  | Unauthorized          |
| 403  | Forbidden             |
| 404  | Not Found             |
| 405  | Method Not Allowed    |
| 422  | Unprocessable Content |
| 500  | Internal Server Error |
| 503  | Service Unavailable   |

You should understand these before learning a web framework.

## **32. JSON and serialization**

JSON is one of the most important data formats in web development.

Python's `json` module handles serialization.

```
import jsonuser = {    "name": "Alice",    "age": 20,    "active": True}data = json.dumps(user, indent=4)print(data)
```

JSON to Python:

```
user = json.loads(data)
```

Read JSON files:

```
with open("config.json", encoding="utf-8") as file:    config = json.load(file)
```

Write JSON files:

```
with open("config.json", "w", encoding="utf-8") as file:    json.dump(config, file, indent=4)
```

The correspondence:

| JSON    | Python          |
| ------- | --------------- |
| Object  | `dict`          |
| Array   | `list`          |
| String  | `str`           |
| Number  | `int` / `float` |
| Boolean | `bool`          |
| Null    | `None`          |

## **33. Making HTTP requests**

Python includes `urllib` in its standard library.

```
from urllib.request import urlopenwith urlopen("https://example.com") as response:    content = response.read().decode("utf-8")print(content)
```

For more convenient HTTP operations, you can install `requests`:

```
python -m pip install requests
```

Example:

```
import requestsresponse = requests.get(    "https://api.github.com")print(response.status_code)print(response.json())
```

POST:

```
response = requests.post(    "https://example.com/api/users",    json={        "name": "Alice",        "age": 20    },    timeout=10)
```

Always use timeouts for network requests.

## **34. Your first web server: FastAPI**

I recommend learning FastAPI first for backend development.

Why?

- Relatively simple syntax.
- Native type-hint integration.
- Automatic API documentation.
- Async support.
- Excellent for REST APIs and AI application backends.

Install:

```
python -m pip install fastapi "uvicorn[standard]"
```

Create `main.py`:

```
from fastapi import FastAPIapp = FastAPI()@app.get("/")def root():    return {"message": "Hello Python"}@app.get("/users/{user_id}")def get_user(user_id: int):    return {        "id": user_id,        "name": "Alice"    }
```

Run:

```
uvicorn main:app --reload
```

Visit:

```
http://127.0.0.1:8000/
```

Automatic documentation:

```
http://127.0.0.1:8000/docs
```

### **HTTP parameters**

Path parameter:

```
@app.get("/users/{user_id}")def get_user(user_id: int):    return {"id": user_id}
```

Query parameter:

```
@app.get("/search")def search(keyword: str, limit: int = 10):    return {        "keyword": keyword,        "limit": limit    }
```

Example:

```
/search?keyword=python&limit=20
```

POST request with a data model:

```
from pydantic import BaseModelclass User(BaseModel):    name: str    age: int@app.post("/users")def create_user(user: User):    return {        "name": user.name,        "age": user.age    }
```

This is an example of how Python type hints become useful in a real application.

## **35. Web framework comparison**

[3.1. Introduction to FastAPI: Lightweight Python Framework to Build APIs | by Kumar Harsh | Medium](https://images.openai.com/static-rsc-4/eh4z2886rabBb13HhBimWGeyDgxq6iELYdWrzIOxUYVsN0lO2dpeSG85z-4byB1vWANo7li7K4_0JYrKoTRheAVyMWRwrKSuLKmoIFToNOazUK5uy4yZziu9ZSwjSLbMCU2qfYRznpypnLK4kgdxV8f6eNVTeszlQShwI4-ew-4?purpose=inline)

**FastAPI**

My recommendation

Modern API development, type hints, async.

[Django Decoded: 100 Mesmerizing Code Snippets and Commands, Unveiling the Journey from Basic to Advanced Mastery](https://images.openai.com/static-rsc-4/TfXCV4YbWw-Lqh3N9gg40W_hsvGZddqWZkKqcAFkbIa00uar27F_iWtcLjvVRMNyp0BvwTmauGITe8DpCUDVX05eSLARdAZ9e4iZvncsD-U65wv09ZY55Xq3hxRcXAQm5DyXqokmSJZo2jWmBTi1PYdQvnMNv2946ZoWiSOGPsc?purpose=inline)

**Django**

Full-stack web framework, ORM, admin, authentication.

[【初めての Flask】Python で Web アプリ？特徴や使い方、Django との違いについても徹底解説！ | 株式会社キカガク](https://images.openai.com/static-rsc-4/Pmftab-q8MRVNHB-O-ig45rZrxXxUQUUPIpgOeXg3ShCrRTv80fAFhvMCic4-IM08VIGFFTEfke-7cSQOJLHDLnLHlHyZ5GWFXhbBeyp2R-K-2VVvJy0eEOe4A_W3LmWilDf0OfV4i3CT8JpHD_JHUCs9Cl63D3uMXSBjMJC-YY?purpose=inline)

**Flask**

Minimal framework, flexible architecture.

[The Core of FastAPI: A Deep Dive into Starlette 🌟🌟🌟 | by Leapcell | Medium](https://images.openai.com/static-rsc-4/KT6tWr_G9nZ1wu_lFzzcuy9KeeciAz9IDzblLoEXag4sKqX1rUjLjlIVKAd9B1vUI5i5J4TPypBA5T0twmvku2ESOjNHGmUgIDD704j0rENabd1L7QNr0xKBT4GCxtuAt9TURXVehuJJHWHNF9lx9slElA6noRrHYFKDkPLW_1A?purpose=inline)

**Starlette**

Lightweight ASGI toolkit, useful for understanding async web architecture.

My suggested learning order:

1. FastAPI: Understand APIs and backend development.
2. SQLAlchemy: Understand database access and ORM.
3. PostgreSQL: Learn relational database engineering.
4. Django: Understand full-stack application architecture.

You don't need to learn all four frameworks simultaneously.

## **36. Database programming**

You need to understand SQL independently of Python.

Start with SQLite because it is included in Python's standard library.

```
import sqlite3connection = sqlite3.connect("app.db")cursor = connection.cursor()cursor.execute("""    CREATE TABLE IF NOT EXISTS users (        id INTEGER PRIMARY KEY,        name TEXT NOT NULL,        age INTEGER    )""")connection.commit()connection.close()
```

Insert data safely:

```
cursor.execute(    "INSERT INTO users (name, age) VALUES (?, ?)",    ("Alice", 20))
```

Read:

```
cursor.execute("SELECT * FROM users")users = cursor.fetchall()for user in users:    print(user)
```

Update:

```
cursor.execute(    "UPDATE users SET age = ? WHERE name = ?",    (21, "Alice"))
```

Delete:

```
cursor.execute(    "DELETE FROM users WHERE name = ?",    ("Alice",))
```

Always use parameterized queries. Never construct SQL queries by concatenating untrusted user input.

### **SQL concepts to learn**

| Concept       | Meaning                            |
| ------------- | ---------------------------------- |
| Table         | Structured data collection         |
| Row           | Record                             |
| Column        | Attribute                          |
| Primary key   | Unique record identifier           |
| Foreign key   | Relationship between tables        |
| Index         | Accelerates certain queries        |
| JOIN          | Combines related tables            |
| Transaction   | Atomic group of operations         |
| ACID          | Transaction reliability properties |
| Normalization | Reducing data redundancy           |

For production web applications, learn PostgreSQL and SQLAlchemy.

## **37. Web development architecture**

A typical backend project might look like this:

```
my_web_app/
├── app/
│   ├── __init__.py
│   ├── main.py
│   ├── config.py
│   ├── database.py
│   │
│   ├── models/
│   │   └── user.py
│   │
│   ├── schemas/
│   │   └── user.py
│   │
│   ├── routes/
│   │   └── users.py
│   │
│   ├── services/
│   │   └── user_service.py
│   │
│   └── repositories/
│       └── user_repository.py
│
├── tests/
├── requirements.txt
└── README.md
```

Understand the responsibilities:

- `routes`: HTTP endpoints and request handling.
- `schemas`: Data validation and serialization.
- `models`: Database entities.
- `services`: Business logic.
- `repositories`: Database access.
- `database`: Connection and session management.
- `config`: Application configuration.

This separation becomes increasingly important as your project grows.

## **38. Testing**

Testing is not optional for serious development.

Python includes `unittest`:

```
import unittestdef add(a, b):    return a + bclass TestMath(unittest.TestCase):    def test_add(self):        self.assertEqual(add(2, 3), 5)if __name__ == "__main__":    unittest.main()
```

I recommend `pytest` for everyday development.

Install:

```
python -m pip install pytest
```

Create `test_math.py`:

```
def add(a, b):    return a + bdef test_add():    assert add(2, 3) == 5
```

Run:

```
pytest
```

Also learn:

- Unit testing.
- Integration testing.
- Mocking.
- Test fixtures.
- API testing.
- Regression testing.

# **Part VI. Python for Data Structures and Algorithms**

For DSA, Python is particularly expressive. However, you should understand its underlying data structures rather than relying on syntax alone.

## **39. Time and space complexity**

Before learning individual data structures, learn Big-O notation.

It describes how resource consumption grows with input size.

| Complexity       | Name         | Example                     |
| ---------------- | ------------ | --------------------------- |
| \\(O(1)\\)       | Constant     | List indexing               |
| \\(O(\log n)\\)  | Logarithmic  | Binary search               |
| \\(O(n)\\)       | Linear       | Linear search               |
| \\(O(n\log n)\\) | Linearithmic | Merge sort                  |
| \\(O(n^2)\\)     | Quadratic    | Basic nested loops          |
| \\(O(2^n)\\)     | Exponential  | Naive recursive Fibonacci   |
| \\(O(n!)\\)      | Factorial    | Generating all permutations |

For example:

```
def find_item(items, target):    for item in items:        if item == target:            return True    return False
```

Time complexity:

\\[ O(n) \\]

Space complexity:

\\[ O(1) \\]

Another example:

```
def all_pairs(items):    for a in items:        for b in items:            print(a, b)
```

Time complexity:

\\[ O(n^2) \\]

You should learn to analyze both time and auxiliary space complexity.

## **40. Python's fundamental data structures**

Understand these implementation characteristics.

| Structure          | Python type         | Typical operation              |
| ------------------ | ------------------- | ------------------------------ |
| Dynamic array      | `list`              | Index: \\(O(1)\\)              |
| Hash table         | `dict`              | Lookup: average \\(O(1)\\)     |
| Hash set           | `set`               | Membership: average \\(O(1)\\) |
| Immutable sequence | `tuple`             | Index: \\(O(1)\\)              |
| FIFO queue         | `collections.deque` | Append/pop: \\(O(1)\\)         |
| Priority queue     | `heapq`             | Push/pop: \\(O(\log n)\\)      |

These complexities are typical, not universal guarantees for every possible input.

### **Stack**

A stack follows LIFO: Last In, First Out.

```
stack = []stack.append(10)stack.append(20)stack.append(30)print(stack.pop())# 30
```

Applications:

- Function call stacks.
- Expression evaluation.
- DFS.
- Undo operations.
- Parentheses matching.

### **Queue**

A queue follows FIFO: First In, First Out.

Don't use `list.pop(0)` for a performance-sensitive queue, because it requires shifting elements.

Use `deque`:

```
from collections import dequequeue = deque()queue.append(10)queue.append(20)queue.append(30)print(queue.popleft())# 10
```

Applications:

- BFS.
- Task scheduling.
- Event processing.
- Message queues.

### **Linked list**

Python does not provide a built-in linked-list type.

You can implement one:

```
class Node:    def __init__(self, value):        self.value = value        self.next = Noneclass LinkedList:    def __init__(self):        self.head = None    def append(self, value):        new_node = Node(value)        if self.head is None:            self.head = new_node            return        current = self.head        while current.next:            current = current.next        current.next = new_node
```

Linked lists are useful for understanding:

- Pointers and references.
- Dynamic memory structures.
- Node traversal.
- Insertion and deletion.

In practical Python applications, lists and deques are usually more useful than manually implemented linked lists.

### **Hash tables**

Python dictionaries and sets are hash-table-based structures.

```
frequency = {}for number in [1, 2, 1, 3, 2, 1]:    frequency[number] = frequency.get(number, 0) + 1print(frequency)
```

There is also a convenient standard library implementation:

```
from collections import Counternumbers = [1, 2, 1, 3, 2, 1]print(Counter(numbers))
```

Understanding hashing is important:

1. Calculate a hash value.
2. Map it to a table position.
3. Handle collisions.
4. Retrieve or modify entries.

### **Heap / Priority queue**

Python provides `heapq`.

```
import heapqnumbers = [5, 2, 8, 1, 3]heapq.heapify(numbers)print(heapq.heappop(numbers))# 1
```

Push:

```
heapq.heappush(numbers, 0)
```

Python's `heapq` implements a min-heap by default.

For a max-heap, you can use negative values:

```
numbers = [5, 2, 8, 1]heap = [-x for x in numbers]heapq.heapify(heap)largest = -heapq.heappop(heap)
```

Applications:

- Dijkstra's algorithm.
- Scheduling.
- Top-K problems.
- Priority-based processing.

### **Trees**

A basic binary tree:

```
class TreeNode:    def __init__(self, value):        self.value = value        self.left = None        self.right = None
```

Construct:

```
root = TreeNode(1)root.left = TreeNode(2)root.right = TreeNode(3)
```

Tree traversal:

```
def preorder(root):    if root is None:        return    print(root.value)    preorder(root.left)    preorder(root.right)
```

Three fundamental traversals:

- Preorder: Root → Left → Right.
- Inorder: Left → Root → Right.
- Postorder: Left → Right → Root.

Also learn:

- Binary search trees.
- AVL trees.
- Red-black trees.
- B-trees.
- Tries.
- Segment trees.

You don't need to implement all these immediately.

### **Graphs**

A graph consists of vertices and edges.

An adjacency list is a convenient representation:

```
graph = {    "A": ["B", "C"],    "B": ["A", "D"],    "C": ["A", "D"],    "D": ["B", "C"]}
```

DFS:

```
def dfs(graph, start, visited=None):    if visited is None:        visited = set()    if start in visited:        return    visited.add(start)    print(start)    for neighbor in graph[start]:        dfs(graph, neighbor, visited)
```

BFS:

```
from collections import dequedef bfs(graph, start):    visited = {start}    queue = deque([start])    while queue:        node = queue.popleft()        print(node)        for neighbor in graph[node]:            if neighbor not in visited:                visited.add(neighbor)                queue.append(neighbor)
```

Notice that BFS naturally uses a queue, whereas DFS can use recursion or an explicit stack.

## **41. Essential algorithms**

Learn these in approximately this order.

### **Searching**

**Linear search**

```
def linear_search(items, target):    for index, value in enumerate(items):        if value == target:            return index    return -1
```

Complexity: \\(O(n)\\).

**Binary search**

Requires sorted input.

```
def binary_search(items, target):    left = 0    right = len(items) - 1    while left <= right:        mid = (left + right) // 2        if items[mid] == target:            return mid        if items[mid] < target:            left = mid + 1        else:            right = mid - 1    return -1
```

Complexity: \\(O(\log n)\\).

### **Sorting**

You should understand:

| Algorithm      | Average time     | Worst time       |
| -------------- | ---------------- | ---------------- |
| Bubble sort    | \\(O(n^2)\\)     | \\(O(n^2)\\)     |
| Selection sort | \\(O(n^2)\\)     | \\(O(n^2)\\)     |
| Insertion sort | \\(O(n^2)\\)     | \\(O(n^2)\\)     |
| Merge sort     | \\(O(n\log n)\\) | \\(O(n\log n)\\) |
| Quick sort     | \\(O(n\log n)\\) | \\(O(n^2)\\)     |
| Heap sort      | \\(O(n\log n)\\) | \\(O(n\log n)\\) |

Python's built-in sorting is Timsort:

```
numbers = [5, 3, 8, 1]numbers.sort()result = sorted(numbers)
```

It is stable and has \\(O(n\log n)\\) worst-case time complexity.

Learn how merge sort, quicksort, and heapsort work internally even though you will rarely need to implement them in production.

### **Dynamic programming**

Dynamic programming is a method for solving problems with overlapping subproblems and optimal substructure.

Example: Fibonacci.

```
def fib(n):    if n <= 1:        return n    dp = [0] * (n + 1)    dp[1] = 1    for i in range(2, n + 1):        dp[i] = dp[i - 1] + dp[i - 2]    return dp[n]
```

Time:

\\[ O(n) \\]

Space:

\\[ O(n) \\]

Learn:

- Memoization.
- Tabulation.
- State transitions.
- Knapsack.
- Longest common subsequence.
- Longest increasing subsequence.
- Grid DP.

### **Other important algorithmic topics**

1. Two pointers.
2. Sliding window.
3. Prefix sums.
4. Binary search on answer.
5. Divide and conquer.
6. Greedy algorithms.
7. Backtracking.
8. Graph traversal.
9. Shortest paths.
10. Minimum spanning trees.
11. Topological sorting.
12. Union-Find / Disjoint Set Union.
13. Bit manipulation.
14. String matching.
15. Monotonic stacks and queues.

## **42. Python-specific DSA techniques**

These are particularly useful in algorithm competitions and technical interviews.

**Frequency counting:**

```
from collections import Countercount = Counter("programming")
```

**Default dictionary:**

```
from collections import defaultdictgraph = defaultdict(list)graph["A"].append("B")
```

**Binary search utilities:**

```
from bisect import bisect_left, bisect_rightnumbers = [1, 2, 2, 2, 3, 4]left = bisect_left(numbers, 2)right = bisect_right(numbers, 2)print(left, right)
```

**Combinations and permutations:**

```
from itertools import combinations, permutationslist(combinations([1, 2, 3], 2))list(permutations([1, 2, 3]))
```

**Infinite iteration:**

```
from itertools import countfor i in count(1):    if i > 5:        break    print(i)
```

**Memoization:**

```
from functools import lru_cache@lru_cache(maxsize=None)def solve(n):    if n <= 1:        return n    return solve(n - 1) + solve(n - 2)
```

**Sorting with multiple keys:**

```
students = [    ("Alice", 90),    ("Bob", 80),    ("Charlie", 90)]students.sort(key=lambda x: (-x[1], x[0]))
```

Sort by score descending, then name ascending.

# **Part VII. Python Engineering Skills**

Knowing grammar is not the same as being able to build maintainable software. These skills connect Python syntax to real engineering.

## **43. Python virtual environments**

On Debian, don't install project dependencies into the system Python environment.

Use `venv`.

```
sudo apt update
sudo apt install python3 python3-venv python3-pip
```

Create a project:

```
mkdir python-project
cd python-project
```

Create an environment:

```
python3 -m venv .venv
```

Activate:

```
source .venv/bin/activate
```

Install packages:

```
python -m pip install requests fastapi uvicorn
```

Run Python:

```
python main.py
```

Deactivate:

```
deactivate
```

Useful commands:

```
python -m pip list
python -m pip freeze
python -m pip show requests
python -m pip install --upgrade requests
```

A typical project:

```
project/
├── .venv/
├── main.py
├── requirements.txt
└── README.md
```

The `.venv` directory should generally not be committed to Git.

## **44. Python project management**

Learn these tools as your projects grow.

| Tool             | Purpose                                    |
| ---------------- | ------------------------------------------ |
| `venv`           | Virtual environments                       |
| `pip`            | Package installation                       |
| `pyproject.toml` | Project configuration and metadata         |
| `uv`             | Fast Python package and project management |
| `pytest`         | Testing                                    |
| `ruff`           | Linting and formatting                     |
| `mypy`           | Static type checking                       |
| `pyright`        | Static type checking                       |
| `pre-commit`     | Automated checks before commits            |
| `git`            | Version control                            |

I recommend learning `pip` and `venv` first, then exploring `uv`.

Example project configuration:

```
[project]
name = "my-python-project"
version = "0.1.0"
requires-python = ">=3.11"
dependencies = [
    "requests",
]

[project.optional-dependencies]
dev = [
    "pytest",
    "ruff",
    "mypy",
]
```

Install the project and development dependencies:

```
python -m pip install -e ".[dev]"
```

## **45. Memory management and Python internals**

Since you are also interested in computer science fundamentals, I recommend understanding these topics rather than treating Python as a black box.

### **Everything is an object**

In Python, integers, strings, lists, functions, and classes are objects.

```
x = 10y = xprint(id(x))print(id(y))
```

Both names initially refer to the same integer object.

### **Mutable versus immutable objects**

Immutable:

- `int`
- `float`
- `bool`
- `str`
- `tuple` (assuming immutable contents)
- `frozenset`

Mutable:

- `list`
- `dict`
- `set`
- Most custom objects

Example:

```
a = [1, 2]b = ab.append(3)print(a)# [1, 2, 3]
```

Both names refer to the same list.

But:

```
a = 10b = ab = 20print(a)# 10
```

Here, rebinding `b` doesn't modify the integer object.

### **Shallow and deep copies**

```
import copya = [[1, 2], [3, 4]]b = copy.copy(a)c = copy.deepcopy(a)
```

- Shallow copy: Creates a new outer object, but nested objects can remain shared.
- Deep copy: Recursively copies nested objects.

### **Garbage collection**

CPython primarily uses reference counting, supplemented by a cyclic garbage collector.

You can inspect reference counts:

```
import sysx = []print(sys.getrefcount(x))
```

Be careful: `getrefcount()` itself creates an additional temporary reference.

Learn these concepts:

1. Object identity.
2. References and aliases.
3. Mutability.
4. Reference counting.
5. Cyclic garbage collection.
6. Stack frames.
7. Heap allocation.
8. Shallow versus deep copying.

This connects Python to the memory-management concepts you encounter in C and Rust.

## **46. Concurrency and parallelism**

Three concepts are especially important.

| Technique       | Best suited for         |
| --------------- | ----------------------- |
| Threading       | Blocking I/O            |
| Multiprocessing | CPU-bound parallel work |
| Asyncio         | High-concurrency I/O    |

Example threading:

```
from concurrent.futures import ThreadPoolExecutordef task(number):    return number * numberwith ThreadPoolExecutor(max_workers=4) as executor:    results = list(executor.map(task, range(10)))print(results)
```

Example multiprocessing:

```
from concurrent.futures import ProcessPoolExecutordef calculate(number):    return number ** 2if __name__ == "__main__":    with ProcessPoolExecutor() as executor:        results = list(executor.map(calculate, range(10)))    print(results)
```

The `if __name__ == "__main__"` guard is important for portable multiprocessing, especially on platforms that use process spawning.

### **The GIL**

The Global Interpreter Lock in conventional CPython builds historically prevents multiple threads from executing Python bytecode simultaneously within one interpreter.

Python 3.13 introduced an optional free-threaded build, but you should not assume that every Python installation has it enabled.

For conventional CPython:

- Threads can still be useful for network and file I/O.
- Multiprocessing is often more suitable for CPU-heavy work.
- Asyncio handles many concurrent I/O tasks efficiently.

# **Part VIII. A Practical Learning Roadmap**

You now have the main language grammar and the important concepts needed for your three directions.

However, learning everything simultaneously is inefficient. I suggest the following sequence.

# **12-week Python roadmap**

Suggested schedule, assuming approximately 1–2 hours of practice per day.

1. **Weeks 1–2: Language foundations**
   - Variables and types.
   - Operators and control flow.
   - Lists, dictionaries, tuples, sets.
   - Functions and comprehensions.
   - Exceptions and modules.

   *Project:* Command-line calculator and file organizer.
2. **Weeks 3–4: Intermediate Python**
   - Classes and object-oriented programming.
   - Iterators and generators.
   - Decorators and context managers.
   - Type hints.
   - Standard library.

   *Project:* A reusable CLI file-management tool.
3. **Weeks 5–6: Linux automation**
   - pathlib and shutil.
   - subprocess.
   - argparse.
   - Logging.
   - Environment variables.
   - Network and process management.

   *Project:* Linux system-monitoring and backup utility.
4. **Weeks 7–8: Web development**
   - HTTP and JSON.
   - FastAPI.
   - SQL and SQLite.
   - PostgreSQL fundamentals.
   - Authentication and validation.
   - Testing.

   *Project:* REST API with a database.
5. **Weeks 9–10: Data structures**
   - Arrays and linked lists.
   - Stacks and queues.
   - Hash tables.
   - Trees and heaps.
   - Graphs.

   *Project:* Implement the major data structures yourself.
6. **Weeks 11–12: Algorithms**
   - Sorting and searching.
   - DFS and BFS.
   - Greedy algorithms.
   - Dynamic programming.
   - Backtracking.
   - Complexity analysis.

   *Project:* Solve 30–50 algorithm problems.

## **47. Recommended learning resources**

These are worth bookmarking. I have prioritized authoritative documentation and educational resources.

[Python color icon in PNG, SVG](https://images.openai.com/static-rsc-4/1zzzJLcH0HIGYi6GPfsRMkdHZZEt706c2p1sYB1lHWQ_nDdXMi99869UD5bQHDNsH4zRCH-pyT89yU1mqz5yKYjTdMIl7T1jLTkUrGvK9g0goE2HvHUPvLLlfSTFyWa-Tv7edlT9bfMNBnlqUVTSib3GmD8jSBbERNrr2TjvS8I?purpose=inline)

**1. Python Official Tutorial**

The primary reference for syntax, data structures, functions, modules, classes, and exceptions.

[Read the official tutorial](https://docs.python.org/3/tutorial/?utm_source=chatgpt.com)

[The Python Standard Library — Python 3.15.0rc1 documentation](https://images.openai.com/static-rsc-4/WF3BINFdDCfz9Dgp4r0AVs_a6V9LON3VWxYcoJSPgUNW2-nbj0ldEivFNP5pqticHoZDrynnfRgSbvMO-l94uvJFm1hW89nLq4RZAqy0_YCpmn4CNKV9NIsYVUmRwukHmWNyrCsx0SETqbAkwsqSQ1nzwz3cfhGhgvFuzqAtd_Q?purpose=inline)

**2. Python Standard Library Reference**

Particularly important for Linux scripting. Learn to navigate this documentation instead of installing a third-party package for everything.

[Standard library reference](https://docs.python.org/3/library/?utm_source=chatgpt.com)

[Learn Python from Harvard University](https://images.openai.com/static-rsc-4/h0Lsq6tq_f-nXpsaKBvFB4Lya2Iob00kTzroKtOed-p2tnKemZ4hqAbY1_nIa7fNQFQa1GDtnH4MTg-eQW3TgfValhFDGc0NdeSR4_qbNe1XiHa3sqwPgJMOerxiDdSTFCJLP0kFk81XuQ5rrCMgV4uTtgHV7Qv3NuiWLbsFIzo?purpose=inline)

**3. CS50P**

A structured introduction with programming exercises and problem-solving.

[Harvard CS50 Python](https://cs50.harvard.edu/python/?utm_source=chatgpt.com)

[Automate the Boring Stuff with Python - Workbook - The Pi Hut](https://images.openai.com/static-rsc-4/xCoaG6mpm5Q0IgW1k61raan6E3zlg11LhUZNhgSfT7mYC_Wm12OpuPphHTXyxN_CZqoKTjkyKYkEifG-puuQ884ZLr4nQ-G96fvjdJmGYhasqmlxJpt_vlQ3qSTImmlC_ebg7wTlAQhGEwPTlA8Q76eAXYAD4KKsyojZndvy9YY?purpose=inline)

**4. Automate the Boring Stuff with Python**

Especially relevant to your Linux automation goals. Covers files, directories, processes, and practical automation.

[Read the book online](https://automatetheboringstuff.com/?utm_source=chatgpt.com)

[Fastapi Logo Png | Fastapi Logo Vector | Lightning-Fast Development  |  Modern API Framework  |  Sleek Python Identity  |  Dynamic Speed Symbol - freepng](https://images.openai.com/static-rsc-4/PYydAgrWzgtUvt-mMkVVvjn87xqfXBlrVl1G2V7D8ArCylQrIu8_gcDF4Zg35KvgA2wOGwEAOcCljq0fzc2UJwuRXVPsWVullDEDIx1w-vd0pqP1KvaD_4dA09L_ZbeFx-4xSNOpis1sUS_OssXjcmEDGI-wWBQewv3s0QNeaVY?purpose=inline)

**5. FastAPI Documentation**

Learn backend development directly from its official tutorial.

[FastAPI tutorial](https://fastapi.tiangolo.com/tutorial/?utm_source=chatgpt.com)

[눈으로 이해하는 ‘알고리즘·프로그래밍’ - 전자신문](https://images.openai.com/static-rsc-4/FSUnI8q_N4CAWDzZwiEuHPaCa5SgQLpc0BIEC9EHuTbGg7CpUy0s-N6tSSbrqau2TckYj5lawzUBuwqGjKVxvJeYdHaRy1eov8TusU3u5YRuOd469MXjpcsPKNJRLHkyaOkHlkJvG0hBaMRp2dxJIJhGen1E0Xe_v657F_x7cdM?purpose=inline)

**6. VisuAlgo**

Visualize trees, sorting, graphs, and other algorithms.

[Explore algorithm visualizations](https://visualgo.net/en?utm_source=chatgpt.com)

[LeetCode 5881. 增量元素之间的最大差值-阿里云开发者社区](https://images.openai.com/static-rsc-4/y7iWHRP3iAl3hfB3HP2XYOVf3P0ISbYA6T5zUFT3iwJVIOtjHTNXIj5Twupg7KEMiZVcVWnkuVSGIFmOMAeqaJgsu4DCujGXQhmOn6yVdXtMGnDpwBKrKJril_VpXBxPbISEGUHgqBUHeu6LVRjABGm3IzjB1OgkYJai9Q83Z3A?purpose=inline)

**7. LeetCode**

Practice algorithmic problem-solving.

[Explore problems](https://leetcode.com/problemset/?utm_source=chatgpt.com)

# **Part IX. How I Recommend You Actually Use Python**

I want to emphasize three different programming styles because they will help you avoid mixing up the requirements of your different projects.

| Direction       | Programming style | What to prioritize                         |
| --------------- | ----------------- | ------------------------------------------ |
| Linux scripting | Procedural        | Functions, files, processes, CLI           |
| Web backend     | Modular + OOP     | Types, HTTP, databases, async              |
| DSA             | Algorithmic       | Collections, complexity, recursion, graphs |

Don't force object-oriented programming into every script. A 30-line Linux utility may be better as five functions than as a collection of classes.

Similarly, don't use Python's built-in `sorted()` as a substitute for understanding sorting algorithms when studying DSA.

## **Your first three practical assignments**

These will test whether you can apply the concepts rather than merely recognize the grammar.

**Your project checklist**

0/3 completed

**Linux: File management CLI**

Create a program that scans a directory, classifies files by extension, calculates file sizes, and generates a JSON report.

Skills: pathlib, argparse, dictionaries, JSON, exceptions

**Web: Personal knowledge API**

Build a FastAPI application that supports creating, reading, updating, and deleting notes. Store the notes in SQLite.

Skills: FastAPI, HTTP, Pydantic, SQL, CRUD, pytest

**DSA: Algorithm toolkit**

Implement binary search, merge sort, a stack, a queue, BFS, DFS, and a graph representation. Analyze each implementation's complexity.

Skills: Lists, dictionaries, recursion, deque, heapq, Big-O

## **One final recommendation: Learn Python through its relationship with C and Rust**

Given your interest in computer systems, I would not recommend learning Python as an isolated language.

Compare these concepts:

| Concept        | C                  | Python                                 | Rust                  |
| -------------- | ------------------ | -------------------------------------- | --------------------- |
| Variables      | Typed declarations | Name bindings                          | Typed bindings        |
| Memory         | Manual management  | Automatic management                   | Ownership             |
| Collections    | Arrays, structs    | List, dict, set                        | Vec, HashMap          |
| Functions      | Functions          | Functions                              | Functions             |
| Types          | Static             | Dynamic                                | Static                |
| Generics       | Limited mechanisms | Runtime-oriented object model / typing | Compile-time generics |
| Concurrency    | Threads, processes | Threads, asyncio, processes            | Threads, async        |
| Error handling | Return codes       | Exceptions                             | Result / Option       |

An especially important distinction: Python variables are references to objects, not C-style storage locations with a declared static type. This is why understanding object identity, mutability, and references matters so much.

My recommended sequence is:

1. Learn Python syntax and write useful programs.
2. Learn the Python object model and standard library.
3. Use Python to automate your Debian environment.
4. Build a FastAPI backend.
5. Study DSA using Python.
6. Compare Python's abstractions with C and Rust to understand what the runtime is doing for you.

**The goal isn't to memorize every Python feature. It's to become capable of reading documentation, understanding unfamiliar code, designing programs, and solving problems independently.**

If we proceed as a structured course, I suggest starting with Python's execution model, variables, object references, built-in types, and control flow, then working through increasingly difficult exercises before moving to Linux automation.
