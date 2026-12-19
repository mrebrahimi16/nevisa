#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>

typedef bool (*Sink)(void *, const int16_t *, size_t);
int capture(void *context, Sink sink);
int desktop(bool toggle);
void display(const char *status, bool active, bool stopping, bool copy);
bool insert_phrase(const char *text);
void copy_text(const char *text);
bool toggle_record(size_t language, size_t pause);
bool poll_events(void);
void copy_last(void);
