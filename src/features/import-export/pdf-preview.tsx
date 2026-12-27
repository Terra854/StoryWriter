/** Renders the reviewed PDF bytes locally, keeping only the requested page on screen. */
import { useEffect, useRef, useState, type ComponentRef } from 'react';
import type {
  PDFDocumentLoadingTask,
  PDFDocumentProxy,
  PDFPageProxy,
  RenderTask,
} from 'pdfjs-dist';

/** Prevent publication when the worker cannot display the current review. */
interface PdfProps {
  data: string;
  onReady?: (ready: boolean) => void;
}

/** Replace the document session whenever a new review supplies different bytes. */
export function PdfPreview(props: PdfProps) {
  return <ReviewedPdf key={props.data} {...props} />;
}

/** Load PDF.js and its bundled worker only when the author requests a fixed-page preview. */
function ReviewedPdf({ data, onReady }: PdfProps) {
  const [pdf, setPdf] = useState<PDFDocumentProxy>();
  const [failed, setFailed] = useState(false);
  const [number, setNumber] = useState(1);
  const [jump, setJump] = useState<string>();
  const pageInput = useRef<ComponentRef<'input'>>(null);
  const [zoom, setZoom] = useState('fit');

  useEffect(() => {
    let closed = false;
    let task: PDFDocumentLoadingTask | undefined;
    async function openReview() {
      const [engine, worker] = await Promise.all([
        import('pdfjs-dist'),
        import('pdfjs-dist/build/pdf.worker.min.mjs?url'),
      ]);
      if (closed) return;
      engine.GlobalWorkerOptions.workerSrc = worker.default;
      const bytes = Uint8Array.from(window.atob(data), (character) => character.charCodeAt(0));
      task = engine.getDocument({ data: bytes, isEvalSupported: false, useSystemFonts: false });
      const document = await task.promise;
      if (!closed) setPdf(document);
    }
    void openReview().catch(() => {
      if (!closed) {
        setFailed(true);
        onReady?.(false);
      }
    });
    return () => {
      closed = true;
      if (task) void task.destroy().catch(() => undefined);
    };
  }, [data, onReady]);

  if (failed) return <p role="alert">Could not preview this PDF. Generate a fresh review.</p>;
  if (!pdf) return <p role="status">Opening PDF…</p>;
  /** Keep focus in the dialog when navigation disables the button at either end. */
  const goToPage = (page: number, movingFocus = false) => {
    setJump(undefined);
    if (Number.isInteger(page) && page >= 1 && page <= pdf.numPages) {
      setNumber(page);
      if (movingFocus && (page === 1 || page === pdf.numPages)) pageInput.current?.focus();
    }
  };
  return (
    <section aria-label="PDF preview" style={{ minWidth: 0 }}>
      <div
        style={{ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: 8, marginBlock: 8 }}
      >
        <button
          type="button"
          className="btn-ghost"
          disabled={number === 1}
          onClick={() => goToPage(number - 1, true)}
        >
          Previous page
        </button>
        <label>
          Page{' '}
          <input
            aria-label="PDF page number"
            type="number"
            min={1}
            max={pdf.numPages}
            ref={pageInput}
            value={jump ?? number}
            onChange={(event) => setJump(event.target.value)}
            style={{ width: '5em' }}
            onKeyDown={(event) => {
              if (event.key === 'Enter') {
                event.preventDefault();
                goToPage(event.currentTarget.valueAsNumber);
              }
            }}
            onBlur={(event) => goToPage(event.currentTarget.valueAsNumber)}
          />{' '}
          of {pdf.numPages}
        </label>
        <button
          type="button"
          className="btn-ghost"
          disabled={number === pdf.numPages}
          onClick={() => goToPage(number + 1, true)}
        >
          Next page
        </button>
        <select
          aria-label="PDF zoom"
          value={zoom}
          onChange={(event) => setZoom(event.target.value)}
        >
          <option value="fit">Fit width</option>
          <option value="1.25">125%</option>
          <option value="1.5">150%</option>
          <option value="2">200%</option>
        </select>
      </div>
      <PdfPage key={number} pdf={pdf} number={number} zoom={zoom} onReady={onReady} />
    </section>
  );
}

/** Give each page its own canvas so a cancelled render can never cover the next page. */
function PdfPage({
  pdf,
  number,
  zoom,
  onReady,
}: {
  pdf: PDFDocumentProxy;
  number: number;
  zoom: string;
  onReady?: PdfProps['onReady'];
}) {
  const canvas = useRef<ComponentRef<'canvas'>>(null);
  const [text, setText] = useState<string>();
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let closed = false;
    let page: PDFPageProxy | undefined;
    let painting: RenderTask | undefined;
    async function paint() {
      page = await pdf.getPage(number);
      if (closed || !canvas.current) return;
      // The output keeps enough samples for the highest zoom without retaining adjacent pages.
      const viewport = page.getViewport({ scale: 2 });
      canvas.current.width = Math.ceil(viewport.width);
      canvas.current.height = Math.ceil(viewport.height);
      painting = page.render({ canvas: canvas.current, viewport });
      const [content] = await Promise.all([page.getTextContent(), painting.promise]);
      if (closed) return;
      setText(
        content.items
          .map((item) => ('str' in item ? item.str + (item.hasEOL ? '\n' : '') : ''))
          .join(''),
      );
      onReady?.(true);
    }
    void paint().catch(() => {
      if (!closed) {
        setFailed(true);
        onReady?.(false);
      }
    });
    return () => {
      closed = true;
      onReady?.(false);
      painting?.cancel();
      page?.cleanup();
    };
  }, [pdf, number, onReady]);

  if (failed) return <p role="alert">Could not preview page {number}. Generate a fresh review.</p>;
  return (
    <>
      <p role="status">
        {text === undefined ? 'Rendering page ' : 'Showing page '}
        {number}
      </p>
      <div
        tabIndex={0}
        aria-label="Scrollable PDF page"
        role="region"
        style={{ overflow: 'auto', maxHeight: '55vh', background: 'rgba(80,80,80,.1)' }}
      >
        <canvas
          ref={canvas}
          role="img"
          aria-label={'PDF page ' + number}
          style={{
            display: 'block',
            width: zoom === 'fit' ? '100%' : Number(zoom) * 100 + '%',
            background: 'white',
          }}
        />
      </div>
      {text !== undefined && (
        <details>
          <summary>Read page text</summary>
          <p style={{ whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' }}>{text}</p>
        </details>
      )}
    </>
  );
}
