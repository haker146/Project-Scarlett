/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {
      colors: {
        scarlett: {
          bg: "#0b0714",
          panel: "#140d24",
          violet: "#7b3fe4",
          pink: "#ff4d8d",
          peach: "#ff9f5a",
          cyan: "#2ee6d6",
        },
      },
    },
  },
  plugins: [],
};
