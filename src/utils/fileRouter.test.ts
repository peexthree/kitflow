import { describe, expect, it } from 'vitest';
import { createQueuedFile, detectFileCategory, getAvailableActions } from './fileRouter';

describe('fileRouter Smart Routing', () => {
  it('routes 1 PDF to compress, watermark, split, and zip', () => {
    const files = [createQueuedFile('C:\\docs\\scan.pdf')];
    const res = getAvailableActions(files);
    expect(res.category).toBe('single_pdf');
    expect(res.actions.map((a) => a.id)).toEqual([
      'pdf_compress',
      'pdf_watermark',
      'pdf_split',
      'create_zip',
    ]);
  });

  it('routes multiple PDFs to merge, compress, watermark, and zip', () => {
    const files = [createQueuedFile('a.pdf'), createQueuedFile('b.pdf')];
    const res = getAvailableActions(files);
    expect(res.category).toBe('multi_pdf');
    expect(res.actions.map((a) => a.id)).toEqual([
      'pdf_merge',
      'pdf_compress',
      'pdf_watermark',
      'create_zip',
    ]);
  });

  it('routes 1 image to include ocr_image, and >1 images without ocr_image', () => {
    const one = getAvailableActions([createQueuedFile('photo.heic')]);
    expect(one.category).toBe('images');
    expect(one.actions.map((a) => a.id)).toContain('ocr_image');
    expect(one.actions.find((a) => a.id === 'convert_images')?.requiredTools).toEqual(['ffmpeg']);

    const many = getAvailableActions([createQueuedFile('1.jpg'), createQueuedFile('2.png')]);
    expect(many.actions.map((a) => a.id)).not.toContain('ocr_image');
    expect(many.actions.find((a) => a.id === 'convert_images')?.requiredTools).toEqual([]);
  });

  it('routes 1 video with GIF and >1 videos without GIF', () => {
    const one = getAvailableActions([createQueuedFile('clip.mov')]);
    expect(one.category).toBe('videos');
    expect(one.actions.map((a) => a.id)).toContain('video_to_gif');

    const many = getAvailableActions([createQueuedFile('1.mp4'), createQueuedFile('2.mkv')]);
    expect(many.actions.map((a) => a.id)).not.toContain('video_to_gif');
  });

  it('routes mixed PDF + images to merge into one PDF, and rejects video + PDF', () => {
    const mixed = getAvailableActions([createQueuedFile('a.pdf'), createQueuedFile('b.png')]);
    expect(mixed.category).toBe('mixed_pdf_images');
    expect(mixed.actions.map((a) => a.id)).toEqual(['pdf_merge', 'create_zip']);

    expect(detectFileCategory([createQueuedFile('a.pdf'), createQueuedFile('v.mp4')])).toBe(
      'unsupported',
    );
  });

  it('routes Office documents (docx/xlsx/pptx) to office_to_pdf and create_zip', () => {
    const res = getAvailableActions([
      createQueuedFile('report.docx'),
      createQueuedFile('table.xlsx'),
    ]);
    expect(res.category).toBe('office');
    expect(res.actions.map((a) => a.id)).toEqual(['office_to_pdf', 'create_zip']);
  });
});
