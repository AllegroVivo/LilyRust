% The grobs LilyPond makes while it translates, for comparing with LilyRust (D25, D27-D31).
% For each score, once translation is over (before layout), prints:
%   System from <grob> to <grob>                  its bounds
%   @<moment>                                     for each moment that grobs were made at
%   <name> by <context>/<translator>              for each grob made then, sorted
%     X <grob>                                    its parents
%     Y <grob>
%     from <grob> to <grob>                         a spanner's bounds
%     <property> <value>                          what was set on it, sorted
% A grob is written as <name>@<the moment it was made>, with #1, #2... in the order they
% were made when that names several grobs, and the System as System. An event is written
% as (event <its first class> <line>:<column>), and markup as the markup macro takes it.
% Contexts are numbered as trace.ily numbers them.
% Properties that layout works out from others, or that we don't keep yet, are left out.
% LilyPond groups accidental-grobs by staff step, and this prints them in one list.

#(define grobs-left-out
   '(; Worked out when read.
     axis-group-parent-X axis-group-parent-Y pure-relevant-grobs pure-Y-common X-common
     Y-common
     ; Containers that never compare equal.
     Y-extent vertical-skylines
     ; Layout callbacks that LilyPond gives grobs when they're made.
     X-extent horizontal-skylines
     ; Not kept yet.
     bounded-by-me
     ; Left over from working out where a dotted rest's dots go.
     dot-stencil font))

% Those also set these, which other grobs have for good reasons.
#(define grobs-left-out-of
   '((DotColumn . padding) (Dots . glyph-name) (Rest . duration-log)))

#(define grobs-names
   (sort (delete-duplicates (append all-backend-properties all-internal-grob-properties))
         symbol<?))

#(define grobs-count 0)
#(define grobs-numbers '())

#(define (grobs-context context)
   (format #f "~a#~a" (ly:context-name context) (assq-ref grobs-numbers context)))

% Each grob made, with its name as the probe writes it.
#(define (grobs-labels made)
   (map (lambda (entry)
          (let* ((name (grob::name (car entry)))
                 (now (cadr entry))
                 (same (filter (lambda (other) (and (eq? (grob::name (car other)) name)
                                                    (equal? (cadr other) now)))
                               made))
                 (label (format #f "~a@~a" name (ly:moment-main now))))
            (cons (car entry)
                  (if (null? (cdr same))
                      label
                      (format #f "~a#~a" label (1+ (list-index (lambda (other) (eq? other entry))
                                                               same)))))))
        made))

% Markup as the markup macro takes it, such as #:vcenter "8".
#(define (grobs-markup markup)
   (if (string? markup)
       (format #f "~s" markup)
       (format #f "#:~a~{ ~a~}"
               (string-drop-right (symbol->string (procedure-name (car markup))) 7)
               (map grobs-markup (cdr markup)))))

#(define (grobs-ref grob labels)
   (or (assq-ref labels grob) (format #f "~a" (grob::name grob))))

#(define (grobs-value value labels)
   (cond ((ly:moment? value) (format #f "(moment ~s)" (format #f "~a" (ly:moment-main value))))
         ((ly:grob? value) (grobs-ref value labels))
         ((ly:grob-array? value)
          (format #f "[~{~a~^ ~}]"
                  (map (lambda (grob) (grobs-ref grob labels)) (ly:grob-array->list value))))
         ((ly:stream-event? value)
          (let ((place (ly:input-file-line-char-column (ly:event-property value 'origin))))
            (format #f "(event ~a ~a:~a)" (car (ly:event-property value 'class))
                    (cadr place) (1+ (cadddr place)))))
         ((and (pair? value) (markup? value)) (format #f "(markup ~a)" (grobs-markup value)))
         ((and (pair? value) (list? value))
          (format #f "(~{~a~^ ~})" (map (lambda (item) (grobs-value item labels)) value)))
         ((pair? value)
          (format #f "(~a . ~a)" (grobs-value (car value) labels) (grobs-value (cdr value) labels)))
         (else (format #f "~s" value))))

#(define (grobs-accidentals groups labels)
   (format #f "[~{~a~^ ~}]"
           (sort (map (lambda (grob) (grobs-ref grob labels)) (append-map cdr groups)) string<?)))

% What was set on `grob`: properties that differ from its defaults, and objects.
#(define (grobs-set grob labels)
   (filter-map
    (lambda (name)
      (and (not (memq name grobs-left-out))
           (not (member (cons (grob::name grob) name) grobs-left-out-of))
           (let ((data (ly:grob-property-data grob name))
                 (default (assq name (ly:grob-basic-properties grob)))
                 (object (ly:grob-object grob name)))
             (cond ((and (or default (not (null? data)))
                         (not (and default (equal? (cdr default) data))))
                    (format #f "  ~a ~a\n" name (grobs-value data labels)))
                   ((null? object) #f)
                   ((eq? name 'accidental-grobs)
                    (format #f "  ~a ~a\n" name (grobs-accidentals object labels)))
                   (else (format #f "  ~a ~a\n" name (grobs-value object labels)))))))
    grobs-names))

#(define (grobs-translator source)
   (let ((text (format #f "~a" source)))
     ; It reads #<Translator Name >.
     (substring text 13 (- (string-length text) 2))))

#(define (grobs-block entry labels)
   (let* ((grob (car entry))
          (parent (lambda (axis label)
                    (let ((parent (ly:grob-parent grob axis)))
                      (if (ly:grob? parent)
                          (format #f "  ~a ~a\n" label (grobs-ref parent labels))
                          "")))))
     (string-append
      (format #f "~a by ~a/~a\n" (grob::name grob) (caddr entry) (cadddr entry))
      (parent X "X") (parent Y "Y")
      (if (ly:spanner? grob)
          (format #f "  from ~a to ~a\n" (grobs-ref (ly:spanner-bound grob LEFT) labels)
                  (grobs-ref (ly:spanner-bound grob RIGHT) labels))
          "")
      (apply string-append (grobs-set grob labels)))))

% In every context, to number it. The Score's prints its grobs.
#(define (grobs context)
   (set! grobs-count (1+ grobs-count))
   (set! grobs-numbers (acons context grobs-count grobs-numbers))
   (let ((made '()))
     (if (eq? (ly:context-name context) 'Score)
         (make-engraver
          (acknowledgers
           ((grob-interface engraver grob source)
            (set! made (cons (list grob (ly:context-current-moment context)
                                   (grobs-context (ly:translator-context source))
                                   (grobs-translator source))
                             made))))
          ((finalize engraver)
           (let* ((system (ly:context-property context 'rootSystem))
                  (made (reverse made))
                  (labels (grobs-labels made)))
             (format #t "System from ~a to ~a\n"
                     (grobs-ref (ly:spanner-bound system LEFT) labels)
                     (grobs-ref (ly:spanner-bound system RIGHT) labels))
             (let loop ((rest made))
               (if (pair? rest)
                   (let* ((now (cadr (car rest)))
                          (these (take-while (lambda (entry) (equal? (cadr entry) now)) rest)))
                     (format #t "@~a\n~{~a~}" (ly:moment-main now)
                             (sort (map (lambda (entry) (grobs-block entry labels)) these)
                                   string<?))
                     (loop (drop rest (length these)))))))))
         (make-engraver))))

\layout {
  \context { \Score \consists #grobs }
  \context { \Staff \consists #grobs }
  \context { \Voice \consists #grobs }
}
