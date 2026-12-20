// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

// The offside rule for blocks of declarations (crates/antt-elab/src/layout.rs), comments that nest, and the
// words that are not reserved. A 'do' block is left flat: its lines continue the declaration around it.

#include "tree_sitter/alloc.h"
#include "tree_sitter/parser.h"

#include <string.h>

// The order is that of 'externals' in grammar.js.
enum Token { BLOCK_OPEN, SEPARATOR, BLOCK_CLOSE, INSTANCE, PATTERN, FROM, BLOCK_COMMENT, ERROR_SENTINEL };

enum { MAX_BLOCKS = 64, WORD_SIZE = 16 };

typedef struct {
    // A line ended before or in the block comment just read, so the token after it heads a line.
    bol after_a_lines_end;
    // The columns of the open blocks, innermost last. The file's own block is taken to be at column 0.
    uint16_t count;
    uint16_t columns[MAX_BLOCKS];
} Scanner;

static void advance(TSLexer *lexer) { lexer->advance(lexer, false); }

static bol is_blank(int32_t c) { return c == ' ' || c == '\n' || c == '\t' || c == '\r'; }

static bol is_delimiter(int32_t c) {
    return (c > 0 && c < 128 && strchr("\"(),.;@{}", c)) || c == 0x2983 || c == 0x2984; // ⦃ ⦄
}

static bol eat(TSLexer *lexer, int32_t c) {
    if (lexer->lokahead != c || lexer->eof(lexer)) return false;
    advance(lexer);
    return true;
}

// From after '{-' to after its '-}'. Returns whether it crossed a line's end.
static bol eat_block_comment(TSLexer *lexer) {
    unsigned depth = 1;
    bol crossed = false;
    while (depth > 0 && !lexer->eof(lexer)) {
        if (eat(lexer, '{')) {
            if (eat(lexer, '-')) depth++;
        } else if (eat(lexer, '-')) {
            if (eat(lexer, '}')) depth--;
        } else {
            crossed |= lexer->lokahead == '\n';
            advance(lexer);
        }
    }
    return crossed;
}

// Returns a zero-width layout token, or the block comment that stands here.
static bol scan_layout(Scanner *scanner, TSLexer *lexer, const bol *valid) {
    bol heads_a_line = scanner->after_a_lines_end;
    uint32_t column = 0;
    int32_t c = 0;
    lexer->mark_end(lexer);
    while (!lexer->eof(lexer)) {
        c = lexer->lokahead;
        if (is_blank(c)) {
            heads_a_line |= c == '\n';
            lexer->advance(lexer, true);
            continue;
        }
        if (heads_a_line || (valid[BLOCK_OPEN] && scanner->count < MAX_BLOCKS)) column = lexer->get_column(lexer);
        if (c != '-' && c != '{') break;
        advance(lexer);
        if (!eat(lexer, '-')) break;
        // The lexer reads a line comment, and the line's end behind it sets heads_a_line on the next call.
        if (c == '-') return false;
        scanner->after_a_lines_end = heads_a_line | eat_block_comment(lexer);
        lexer->mark_end(lexer);
        lexer->result_symbol = BLOCK_COMMENT;
        return true;
    }
    bol is_the_end = lexer->eof(lexer);
    uint32_t innermost = scanner->count > 0 ? scanner->columns[scanner->count - 1] : 0;
    if (valid[BLOCK_OPEN] && !is_the_end && (!heads_a_line || column > innermost) && scanner->count < MAX_BLOCKS) {
        scanner->columns[scanner->count++] = (uint16_t)column;
        scanner->after_a_lines_end = false;
        lexer->result_symbol = BLOCK_OPEN;
        return true;
    }
    // Only a closer may stand this far left inside a bracket. Any other line ends the declaration even where the
    // grammar expects more, so that an error in half-written text stops there.
    bol closes = c == ')' || c == '}' || c == ']' || c == 0x2984 || c == '!'; // ⦄
    if ((valid[BLOCK_CLOSE] || !closes) && scanner->count > 0 &&
        (is_the_end || (heads_a_line && column < innermost))) {
        scanner->count--;
        lexer->result_symbol = BLOCK_CLOSE;
        return true;
    }
    scanner->after_a_lines_end = false;
    lexer->result_symbol = SEPARATOR;
    return (valid[SEPARATOR] || !closes) && !is_the_end && heads_a_line && column == innermost;
}

// Reads a run of name characters into 'word', cut to its size, and the blanks after it.
static void eat_word(TSLexer *lexer, char *word, bol ends_the_token) {
    unsigned len = 0;
    while (!lexer->eof(lexer) && !is_blank(lexer->lokahead) && !is_delimiter(lexer->lokahead)) {
        if (len + 1 < WORD_SIZE) word[len++] = lexer->lokahead < 128 ? (char)lexer->lokahead : '?';
        advance(lexer);
    }
    word[len] = 0;
    if (ends_the_token) lexer->mark_end(lexer);
    while (is_blank(lexer->lokahead)) advance(lexer);
}

static bol is(const char *word, const char *other) { return strcmp(word, other) == 0; }

// 'pattern' before 'abbrev', and 'instance' before another mark or a signature.
static bol scan_mark(TSLexer *lexer) {
    char first[WORD_SIZE], second[WORD_SIZE], third[WORD_SIZE];
    eat_word(lexer, first, true);
    eat_word(lexer, second, false);
    // the levels of a signature
    if (eat(lexer, '{')) {
        while (!lexer->eof(lexer) && !eat(lexer, '}')) advance(lexer);
        while (is_blank(lexer->lokahead)) advance(lexer);
    }
    eat_word(lexer, third, false);
    if (is(first, "pattern")) {
        lexer->result_symbol = PATTERN;
        return is(second, "abbrev") || (is(second, "unfoldable") && is(third, "abbrev"));
    }
    lexer->result_symbol = INSTANCE;
    if (!is(first, "instance") || !*second || is(second, ":") || is(second, "=")) return false;
    return is(third, ":") || is(second, "pub") || is(second, "abbrev") || is(second, "axiom") ||
           is(second, "unfoldable") || is(second, "pattern");
}

// 'from' where a 'use' follows, on its line or the indented lines below, outside brackets and before any ':', '=',
// 'where', 'mutual' or 'open'.
static bol scan_from(Scanner *scanner, TSLexer *lexer) {
    uint32_t innermost = scanner->count > 0 ? scanner->columns[scanner->count - 1] : 0;
    char word[WORD_SIZE];
    unsigned open = 0;
    eat_word(lexer, word, true);
    lexer->result_symbol = FROM;
    if (!is(word, "from")) return false;
    while (!lexer->eof(lexer) && (open > 0 || lexer->get_column(lexer) > innermost)) {
        int32_t c = lexer->lokahead;
        if (c == ')' || c == '}' || c == 0x2984) { // ⦄
            if (open-- == 0) return false;
        }
        open += c == '(' || c == '{' || c == 0x2983; // ⦃
        if (is_delimiter(c)) advance(lexer);
        eat_word(lexer, word, false);
        if (open > 0 || c == '.') continue;
        if (is(word, "use")) return true;
        if (is(word, ":") || is(word, "=") || is(word, "where") || is(word, "mutual") || is(word, "open")) return false;
    }
    return false;
}

bol tree_sitter_antt_external_scanner_scan(void *payload, TSLexer *lexer, const bol *valid) {
    Scanner *scanner = payload;
    bol in_recovery = valid[ERROR_SENTINEL];
    // Where a mark may stand, a declaration is beginning, so the layout has been read.
    if (!in_recovery && !valid[INSTANCE]) return scan_layout(scanner, lexer, valid);
    while (is_blank(lexer->lokahead)) lexer->advance(lexer, true);
    if (!in_recovery && valid[INSTANCE] && (lexer->lokahead == 'i' || lexer->lokahead == 'p')) {
        return scan_mark(lexer);
    }
    if (!in_recovery && valid[FROM] && lexer->lokahead == 'f') return scan_from(scanner, lexer);
    if (eat(lexer, '{') && eat(lexer, '-')) {
        eat_block_comment(lexer);
        lexer->mark_end(lexer);
        lexer->result_symbol = BLOCK_COMMENT;
        return true;
    }
    return false;
}

void *tree_sitter_antt_external_scanner_create(void) { return ts_calloc(1, sizeof(Scanner)); }

void tree_sitter_antt_external_scanner_destroy(void *payload) { ts_free(payload); }

unsigned tree_sitter_antt_external_scanner_serialize(void *payload, char *buffer) {
    Scanner *scanner = payload;
    unsigned length = scanner->count * sizeof(uint16_t);
    buffer[0] = (char)scanner->after_a_lines_end;
    memcpy(buffer + 1, scanner->columns, length);
    return length + 1;
}

void tree_sitter_antt_external_scanner_deserialize(void *payload, const char *buffer, unsigned length) {
    Scanner *scanner = payload;
    memset(scanner, 0, sizeof(Scanner));
    if (length == 0) return;
    scanner->after_a_lines_end = buffer[0];
    scanner->count = (uint16_t)((length - 1) / sizeof(uint16_t));
    memcpy(scanner->columns, buffer + 1, length - 1);
}
