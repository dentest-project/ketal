Feature: Register
  Anyone can create an account, as long as nobody already uses its username or email.

  Background:
    Given these people are registered:
      | username | email             |
      | Alice    | alice@example.com |

  Scenario: Someone registers with a new username and email
    When I want to register with:
      | username | Bob             |
      | email    | bob@example.com |
      | password | correct horse   |
    Then the answer contains:
      | username | Bob             |
      | email    | bob@example.com |

  Scenario: A new account can be used to log in
    When I want to register with:
      | username | Bob             |
      | email    | bob@example.com |
      | password | correct horse   |
    And I want to login with:
      | subject  | Bob           |
      | password | correct horse |
    Then it succeeds

  Scenario: The username is already used
    When I want to register with:
      | username | Alice           |
      | email    | bob@example.com |
      | password | correct horse   |
    Then it fails because the user already exists

  Scenario: The email is already used
    When I want to register with:
      | username | Bob               |
      | email    | alice@example.com |
      | password | correct horse     |
    Then it fails because the user already exists
