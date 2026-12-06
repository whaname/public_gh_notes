# python guide

## Python Language Foudations

### Python execution model
source code -> parser & compiler -> bytecode -> virtual machine

Execute a file
python3 main.py
main.py is the true entry point and imports every other module
There is no umimported modules need to run
No build/ compile step is needed
Dependencies are installed
Package structure is correct

### Variable and assignment

Python variables are names bound to objects
no need to declare a variable's type
mutiple assignment
super syntax sugar

```python
a, b = 10, 20
a, b = b, a
print(a, b)
# Unpacking
first, second, third = [1 ,2, 3]
first, *middle, last = [1, 2, 3, 4, 5]
```
middle type -> list
starred can only have one in an assignment expression.
Naming conventions

var snake_case user_name
func snake_case get_user() func can be distinguished by the parentheses.
Class PascalCase UserAccount
Constant UPPER_CASE
Module snake_case can be distinguished by .py file_utils.py
Private convention Leading underscore _interna_data

a ** b # Exponentation

useful numeric functions

abs round(3.14, 2)
# round(3.12131, 2) the bits number that are kept after the point.
pow(2, 3) divmod(10, 3) min(1, 2, 3) max(1, 2, 3) sum(1, 2, 3)
