#include <w2c/config.h>

#include "XeTeX_ext.h"

#include "pdfimage.h"

int pdf_get_rect(char *filename, int page_num, int pdf_box, realrect *box)
{
	(void)filename, (void)page_num, (void)pdf_box, (void)box;
	return -1;
}

int pdf_count_pages(char *filename)
{
	(void)filename;
	return 0;
}
