/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {
      colors: {
        scarlett: {
          bg: "#09080f",
          panel: "#12101c",
          pink: "#ff3b7f",
          amber: "#ff8c42",
          cyan: "#2be3ff",
        },
      },
    },
  },
  plugins: [],
};
