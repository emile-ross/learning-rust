#include <stdio.h>
#include <limits.h>
#include <stdlib.h>


int main(void)
{
	char *str = "123";

	/* UNSAFE !!! 
	 * (no error checking) 
	 * this returns 0 on error
	 * int a = atoi(str); */

	/* safe: */
	char *endptr;
	long raw_value = strtol(str, &endptr, 10);
	if (*endptr != '\0')
	{
		fprintf(stderr, "Invalid integer\n");
		return 1;
	}

	if (raw_value > INT_MAX || raw_value < INT_MIN)
	{
		fprintf(stderr, "Out of bounds integer value\n");
		return 2;
	}
	int result = (int)raw_value;

	printf("str: %s\nint: %d\n", str, result);

	return 0;
}
