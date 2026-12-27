/** Exercise actual PDF byte handoff, page navigation and cleanup at the PDF.js boundary. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { PdfPreview } from './pdf-preview';

/** The mock observes decoded documents and renderer calls without installing a native canvas. */
const viewer = vi.hoisted(() => ({
  request: vi.fn(),
  destroy: vi.fn(async () => undefined),
  paint: vi.fn(() => ({ promise: Promise.resolve(), cancel: vi.fn() })),
}));
vi.mock('pdfjs-dist', () => ({
  GlobalWorkerOptions: {},
  getDocument: (input: { data: Uint8Array }) => {
    viewer.request(input.data);
    return {
      destroy: viewer.destroy,
      promise: Promise.resolve({
        numPages: 2,
        getPage: async (number: number) => ({
          getViewport: () => ({ width: 432, height: 648 }),
          render: viewer.paint,
          getTextContent: async () => ({ items: [{ str: 'Text on page ' + number }] }),
          cleanup: vi.fn(),
        }),
      }),
    };
  },
}));

it('paints reviewed bytes one page at a time and releases the document on close', async () => {
  const { unmount } = render(<PdfPreview data={window.btoa('%PDF-1.7')} />);
  expect(await screen.findByText('Text on page 1')).toBeInTheDocument();
  expect(Array.from(viewer.request.mock.calls[0][0])).toEqual(
    Array.from('%PDF-1.7', (character) => character.charCodeAt(0)),
  );
  expect(screen.getByRole('button', { name: 'Previous page' })).toBeDisabled();
  fireEvent.click(screen.getByRole('button', { name: 'Next page' }));
  expect(await screen.findByText('Text on page 2')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Next page' })).toBeDisabled();
  expect(viewer.paint).toHaveBeenCalledTimes(2);
  expect(screen.getByRole('img', { name: 'PDF page 2' })).toHaveAttribute('width', '432');
  const jump = screen.getByRole('spinbutton', { name: 'PDF page number' });
  jump.focus();
  fireEvent.change(jump, { target: { value: '1' } });
  fireEvent.keyDown(jump, { key: 'Enter' });
  await screen.findByText('Text on page 1');
  expect(jump).toHaveFocus();
  fireEvent.change(jump, { target: { value: '20' } });
  fireEvent.keyDown(jump, { key: 'Enter' });
  expect(jump).toHaveValue(1);
  fireEvent.change(screen.getByRole('combobox', { name: 'PDF zoom' }), {
    target: { value: '1.5' },
  });
  expect(screen.getByRole('img', { name: 'PDF page 1' })).toHaveStyle({ width: '150%' });
  unmount();
  await waitFor(() => expect(viewer.destroy).toHaveBeenCalled());
});

it('shows a readable error when a replacement document cannot be decoded', async () => {
  const ready = vi.fn();
  const result = render(<PdfPreview data={window.btoa('Document')} onReady={ready} />);
  await screen.findByText('Text on page 1');
  expect(ready).toHaveBeenLastCalledWith(true);
  result.rerender(<PdfPreview data="!invalid!" onReady={ready} />);
  expect(await screen.findByRole('alert')).toHaveTextContent('Could not preview');
  expect(ready).toHaveBeenLastCalledWith(false);
  expect(screen.queryByText('Text on page 1')).toBeNull();
});
