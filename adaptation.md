Adaptations We Made to the Original Design

We removed the university background to avoid specific references to Stellenbosch University, making the platform easily adaptable for use across various universities. This change was applied to both lecturer and student screens, and we added a custom banner to maintain a clean, branded look.

On the login page, we removed the tab navigation and repositioned the Sign Up button below the Sign In option to follow a more standard and widely recognized login layout.

We added a proper navigation bar at the top of the card instead of only displaying tab names. A navigation bar is more scalable, accessible, and user-friendly across pages and devices than a limited tab-based setup.

We replaced the Terms and Conditions redirect with a pop-up overlay on the login page. This keeps users in the same flow, reducing navigation time and drop-offs while still ensuring they review and agree before proceeding.

We replaced the live calendar feature for lecturers with a Lecturer Class Schedule form. This approach is simpler to use and far easier to implement in Rust with the Leptos framework than a dynamic, event-driven calendar component.

We initially planned to implement an OTP verification system via email for new account creation but could not complete it due to time constraints and technical complexity. We instead added otp feature that just generates a random 4 digit number everytime a user clicks generate and it displays on the screen. The user can then enter that number and it gets verified.

Live notifications next to the profile icon could not be implemented because real-time updates require persistent connections (e.g., WebSockets), which are complex to handle efficiently within Rust and Leptos.

We replaced full error-handling pages with inline error messages on the same screen to simplify navigation, improve user experience, and reduce unnecessary page reloads for faster issue resolution.

We replaced the live map verification with a simpler “Get Location” page that only checks and displays whether the user is within the class radius because it reduces implementation complexity, improves performance, and provides faster, more focused feedback without the overhead of rendering and maintaining a real-time map.