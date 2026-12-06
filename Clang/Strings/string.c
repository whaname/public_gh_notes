/* strlen()	获取字符串长度
strcpy()	复制字符串
strncpy()	限长复制（仍需注意终止符）
strcmp()	比较字符串
strcat()	拼接字符串
strchr()	查找字符
strstr()	查找子字符串*/
// # struct 
/*
- Defining Structures
  - 
• Declaring Structure Variables
• Accessing Structure Members:
• Bit Fields
• Size of Structures:
*/
# define da_append(xs, x) \
do {
	size++;
	if (cap == 0) {
		cap = 256;
	}
	if (size > cap) {
		xs.cap *= 2;
	}
	xs.items = realloc(xs.items, sizeof(xs.items) * xs.cap;
} while(0)
typedef struct {
	int* items;
	int cap;
	int size;
} dynmc_arr;

