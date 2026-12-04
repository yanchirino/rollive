<div class="dots" aria-hidden="true">
  <span></span>
  <span></span>
  <span></span>
</div>

<style>
  .dots {
    --size: 20px;
    --cycle: 1.8s;

    display: flex;
    justify-content: center;
    gap: var(--space-lg);
  }

  span {
    position: relative;
    width: var(--size);
    height: var(--size);
    border: 2px solid var(--color-accent-default);
    border-radius: var(--radius-full);
    animation: hop var(--cycle) cubic-bezier(0.45, 0, 0.55, 1) infinite;
  }

  span::after {
    position: absolute;
    inset: 2px;
    border-radius: inherit;
    background: var(--color-accent-default);
    content: '';
    transform: scale(0);
    animation: fill var(--cycle) cubic-bezier(0.65, 0, 0.35, 1) infinite;
  }

  span:nth-child(2),
  span:nth-child(2)::after {
    animation-delay: calc(var(--cycle) / 6);
  }

  span:nth-child(3),
  span:nth-child(3)::after {
    animation-delay: calc(var(--cycle) / 3);
  }

  @keyframes hop {
    0%,
    60%,
    100% {
      transform: translateY(0) scale(1);
      box-shadow: none;
    }

    15% {
      transform: translateY(-10px) scale(1.15);
      box-shadow: 0 0 16px var(--color-accent-default);
    }

    30% {
      transform: translateY(0) scale(0.92, 1.08);
    }

    40% {
      transform: translateY(0) scale(1);
    }
  }

  @keyframes fill {
    0%,
    100% {
      opacity: 0;
      transform: scale(0);
    }

    15%,
    45% {
      opacity: 1;
      transform: scale(1);
    }

    70% {
      opacity: 0;
      transform: scale(1.6);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    span {
      animation: none;
    }

    span::after {
      animation-duration: calc(var(--cycle) * 2);
    }
  }
</style>
