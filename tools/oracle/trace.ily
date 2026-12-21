% What LilyPond does while it translates, for comparing with LilyRust (D25). Prints, one
% line each:
%   <moment> <context> created in <parent>
%   <moment> <context> hears <event class> [<pitch>]
%   <moment> <context> <property> = <value>     at the end of a timestep, when it changed
% Contexts are numbered in the order they're made, across all scores: Score#1, Staff#2...
% Events that only LilyPond's internals send (SetProperty, CreateContext, ...) are left out.

#(define trace-count 0)
#(define trace-numbers '())

#(define (trace-name context)
   (let ((number (assq-ref trace-numbers context)))
     (if number
         (format #f "~a#~a" (ly:context-name context) number)
         (format #f "~a" (ly:context-name context)))))

#(define (trace-now context)
   (format #f "~a" (ly:moment-main (ly:context-current-moment context))))

#(define (trace-value value)
   (cond ((ly:moment? value) (format #f "(moment ~s)" (format #f "~a" (ly:moment-main value))))
         ((ly:pitch? value)
          (if (zero? (ly:pitch-alteration value))
              (format #f "(ly:make-pitch ~a ~a)" (ly:pitch-octave value) (ly:pitch-notename value))
              (format #f "(ly:make-pitch ~a ~a ~a)" (ly:pitch-octave value) (ly:pitch-notename value)
                      (ly:pitch-alteration value))))
         (else (format #f "~s" value))))

#(define trace-properties
   '((Score measurePosition measureLength currentBarNumber timeSignatureFraction whichBar
            measureStartNow)
     (Staff clefGlyph clefPosition middleCClefPosition middleCOffset middleCPosition
            clefTransposition clefTranspositionStyle hasAxisGroup hasStaffSpacing)))

#(define trace-internal
   '(SetProperty UnsetProperty CreateContext ChangeParent RemoveContext Override Revert
     AnnounceNewContext))

#(define (trace context)
   (let ((shown '())
         (properties (or (assq-ref trace-properties (ly:context-name context)) '())))
     (set! trace-count (1+ trace-count))
     (set! trace-numbers (acons context trace-count trace-numbers))
     (format #t "~a ~a created in ~a\n"
             (trace-now context) (trace-name context) (trace-name (ly:context-parent context)))
     (make-engraver
      (listeners
       ((StreamEvent engraver event)
        (let ((class (car (ly:event-property event 'class)))
              (pitch (ly:event-property event 'pitch #f)))
          (if (not (memq class trace-internal))
              (format #t "~a ~a hears ~a~a\n" (trace-now context) (trace-name context) class
                      (if pitch (format #f " ~a" (trace-value pitch)) ""))))))
      ((stop-translation-timestep engraver)
       (for-each
        (lambda (property)
          (let ((value (ly:context-property context property)))
            (let ((text (if (null? value) "unset" (trace-value value))))
              (if (not (equal? text (or (assq-ref shown property) "unset")))
                  (begin
                    (format #t "~a ~a ~a = ~a\n" (trace-now context) (trace-name context)
                            property text)
                    (set! shown (assq-set! shown property text)))))))
        properties)))))

\layout {
  \context { \Score \consists #trace }
  \context { \Staff \consists #trace }
  \context { \Voice \consists #trace }
}
