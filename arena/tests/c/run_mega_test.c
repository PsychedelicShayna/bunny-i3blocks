// arena.h has a test suite and no way to run it: the main() at the bottom needs
// COMPILED_AS_C_TU to be undefined, and the header defines it itself, just above.
#include "arena.h"

int main(void)
{
    return mega_test();
}
