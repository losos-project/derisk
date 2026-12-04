/* An app's page (`StoreApp::app_page`): a card with its icon (96 px),
 * summary, the actions (Install, or Open, Update and Remove, with the
 * confirmation) and its category buttons; About; Ratings and reviews;
 * What's new with Earlier releases; Details and links. */

import { Fragment } from "react";
import { AppIcon, Blocks, CardBox, EmptyState, Release, Subheading } from "../components.tsx";
import { Button, type ButtonVariant } from "../frame/Button.tsx";
import type { Action, ActionView, RatingsView, ReviewView, View } from "../types.ts";

type AppView = Extract<View, { kind: "app" }>;

function variantOf(action: ActionView): ButtonVariant {
  if (action.destructive) return "destructive";
  if (action.outline) return "outline";
  return "default";
}

function Actions({
  view,
  onAct,
}: {
  view: AppView;
  onAct: (action: Action, id: string | null) => void;
}) {
  return (
    <div className="df-app__actions">
      {view.confirmRemove && view.confirmText !== null ? <span>{view.confirmText}</span> : null}
      {view.actions.map((action) => (
        <Button
          key={action.action}
          variant={variantOf(action)}
          enabled={action.enabled}
          tooltip={action.tooltip}
          onClick={() => onAct(action.action, view.id)}
        >
          {action.label}
        </Button>
      ))}
    </div>
  );
}

function Ratings({ ratings }: { ratings: RatingsView }) {
  const total = Math.max(1, ratings.total);
  return (
    <div className="df-ratings">
      <div className="df-ratings__summary">
        <span className="df-ratings__average">{ratings.average.toFixed(1)}</span>
        <span>{ratings.starsText}</span>
        <span className="df-note">{ratings.total === 1 ? "1 rating" : `${ratings.total} ratings`}</span>
      </div>
      <div className="df-ratings__bars">
        {[5, 4, 3, 2, 1].map((n) => {
          const count = ratings.stars[n - 1] ?? 0;
          return (
            <div className="df-ratings__row" key={n}>
              <span>{`${n} ★`}</span>
              <span className="df-ratings__bar">
                <span style={{ width: `${(count / total) * 100}%` }} />
              </span>
              <span className="df-note">{count}</span>
            </div>
          );
        })}
      </div>
    </div>
  );
}

function Review({ review }: { review: ReviewView }) {
  return (
    <div className="df-review">
      <div className="df-review__head">
        <span>{"★".repeat(review.stars)}</span>
        {review.summary !== "" ? <span className="df-strong">{review.summary}</span> : null}
      </div>
      <p className="df-note">{review.by}</p>
      {review.text !== "" ? <p>{review.text}</p> : null}
    </div>
  );
}

export function AppPage({
  view,
  onAct,
  onCategory,
  onLink,
}: {
  view: AppView;
  onAct: (action: Action, id: string | null) => void;
  onCategory: (id: string, section: string | null) => void;
  onLink: (url: string) => void;
}) {
  if (view.missing !== null) {
    return (
      <CardBox>
        <EmptyState title={view.missing.title} text={view.missing.text} />
      </CardBox>
    );
  }
  return (
    <div className="df-scroll">
      <CardBox>
        <div className="df-app__head">
          <AppIcon file={view.icon} name={view.name} size={96} />
          <div className="df-app__info">
            <p>{view.summary}</p>
            <Actions view={view} onAct={onAct} />
            {view.categories.length > 0 ? (
              <div className="df-app__categories">
                {view.categories.map((category) => (
                  <Fragment key={category.id}>
                    <button
                      type="button"
                      className="df-button df-button--secondary"
                      onClick={() => onCategory(category.id, null)}
                    >
                      {category.title}
                    </button>
                    {category.sections.map((section) => (
                      <button
                        type="button"
                        className="df-button df-button--secondary df-button--small"
                        key={section.id}
                        onClick={() => onCategory(category.id, section.id)}
                      >
                        {section.title}
                      </button>
                    ))}
                  </Fragment>
                ))}
              </div>
            ) : null}
          </div>
        </div>
      </CardBox>

      {view.description.length > 0 ? (
        <>
          <Subheading>About</Subheading>
          <CardBox>
            <Blocks blocks={view.description} />
          </CardBox>
        </>
      ) : null}

      <Subheading>Ratings and reviews</Subheading>
      <CardBox>
        {view.reviewsState === "ready" ? (
          <>
            {view.ratings !== null ? (
              <Ratings ratings={view.ratings} />
            ) : view.reviewsNote !== null ? (
              <p className="df-note">{view.reviewsNote}</p>
            ) : null}
            {view.reviews.map((review, index) => (
              <Review key={index} review={review} />
            ))}
          </>
        ) : view.reviewsState === "failed" ? (
          <p className="df-note" title={view.reviewsError ?? undefined}>
            {view.reviewsNote}
          </p>
        ) : (
          <div className="df-inline">
            <span className="df-spinner" role="status" aria-label={view.reviewsNote ?? ""} />
            <span className="df-note">{view.reviewsNote}</span>
          </div>
        )}
      </CardBox>

      {view.latest !== null ? (
        <>
          <Subheading>What&apos;s new</Subheading>
          <CardBox>
            <Release release={view.latest} />
            {view.earlier.length > 0 ? (
              <details className="df-earlier">
                <summary>Earlier releases</summary>
                {view.earlier.map((release, index) => (
                  <Release key={index} release={release} />
                ))}
              </details>
            ) : null}
          </CardBox>
        </>
      ) : null}

      <Subheading>Details</Subheading>
      <CardBox>
        <dl className="df-details">
          {view.details.map((row) => (
            <div className="df-details__row" key={row.label}>
              <dt>{row.label}</dt>
              <dd>{row.value}</dd>
            </div>
          ))}
        </dl>
        {view.links.length > 0 ? (
          <div className="df-links">
            {view.links.map((link) => (
              <button
                type="button"
                className="df-link"
                key={link.url}
                title={link.url}
                onClick={() => onLink(link.url)}
              >
                {link.name}
              </button>
            ))}
          </div>
        ) : null}
      </CardBox>
    </div>
  );
}
