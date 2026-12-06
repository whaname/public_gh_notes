#!/usr/bin/env python3
# The first line is 'shebang', write at the first line of the script, it tells the Linux use the `python3` in env to run this program, then you can use `chmod +x name.py` `$ ./name.py` to run the script
def main():
    first, *middle, last = [1, 2, 3, 4, 5]
    print(type(first))
    print(type(middle))
    print(last)
if __name__ == "__main__":
    main()
# entry judgement
# when you run this script directly, python will change this file __name__ -> "__main__"
# when this file is import by the other file, __name__ is the module name not "__main__", so it won't be identified as the main function
