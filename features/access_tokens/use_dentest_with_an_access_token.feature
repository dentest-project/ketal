Feature: Use Dentest with an access token
  An agent holding someone's access token uses Dentest with the rights of that person,
  within what the token allows. It can never manage the account, its assistants or its access tokens.

  Background:
    Given these people are registered:
      | username | password      |
      | Alice    | correct horse |
      | Bob      | correct horse |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "Sign up" has the scenario "Signing up"
    And Alice has the access token "dentest_pat_alice" named "Alice's agent", to read and write
    And Alice has the access token "dentest_pat_alice_reader" named "Alice's reader", to read
    And Bob has the access token "dentest_pat_bob" named "Bob's agent", to read and write

  Scenario: The agent acts for the owner of the token
    When an agent uses the access token "dentest_pat_alice" to list my projects
    Then the answer lists:
      | title  |
      | Rocket |

  Scenario: The agent edits a feature for the owner of the token
    When an agent uses the access token "dentest_pat_alice" to rename the scenario with:
      | feature  | Sign up     |
      | scenario | Signing up  |
      | title    | Registering |
    Then the answer contains:
      | scenarios | Registering |

  Scenario: The agent is refused what the owner of the token is refused
    When an agent uses the access token "dentest_pat_bob" to rename the scenario with:
      | feature  | Sign up     |
      | scenario | Signing up  |
      | title    | Registering |
    Then it fails because I am not allowed to write in the project

  Scenario: A new token can be used at once
    Given I am signed in as Alice
    When I want to create an access token with:
      | name   | Continuous integration |
      | scopes | read                   |
    And an agent uses the access token "dentest_pat_secret-1" to list my projects
    Then the answer lists:
      | title  |
      | Rocket |

  Scenario: A token to read lets the agent read
    When an agent uses the access token "dentest_pat_alice_reader" to show the feature with:
      | feature | Sign up |
    Then the answer contains:
      | title     | Sign up    |
      | scenarios | Signing up |

  Scenario: A token to read does not let the agent change anything
    When an agent uses the access token "dentest_pat_alice_reader" to rename the scenario with:
      | feature  | Sign up     |
      | scenario | Signing up  |
      | title    | Registering |
    Then it fails because the access token is not allowed to write

  Scenario Outline: The agent cannot manage the account
    When an agent uses the access token "dentest_pat_alice" to <action>
    Then it fails because an access token cannot manage the account

    Examples:
      | action                |
      | close my account      |
      | list my assistants    |
      | list my access tokens |

  Scenario: The agent cannot change the personal information of the account
    When an agent uses the access token "dentest_pat_alice" to update my personal information with:
      | username | Mallory             |
      | email    | mallory@example.com |
    Then it fails because an access token cannot manage the account

  Scenario: The agent cannot log in
    When an agent uses the access token "dentest_pat_alice" to login with:
      | subject  | Alice         |
      | password | correct horse |
    Then it fails because an access token cannot manage the account

  Scenario: The agent cannot create another access token
    When an agent uses the access token "dentest_pat_alice" to create an access token with:
      | name   | Hidden door |
      | scopes | read, write |
    Then it fails because an access token cannot manage the account

  Scenario: The agent cannot revoke an access token
    When an agent uses the access token "dentest_pat_alice" to revoke the access token with:
      | access token | Alice's reader |
    Then it fails because an access token cannot manage the account

  Scenario: Requests sent together are each checked
    When an agent holding the access token "dentest_pat_alice_reader" asks at once to:
      | list my projects       |
      | create an organization |
      | close my account       |
    Then the requests ended like this:
      | list my projects       | answered                                  |
      | create an organization | the access token is not allowed to write  |
      | close my account       | an access token cannot manage the account |

  Scenario: An expired token is refused
    Given Alice has the access token "dentest_pat_old" named "Old agent", to read and write, that expired 5 minutes ago
    When an agent uses the access token "dentest_pat_old" to list my projects
    Then they are denied access

  Scenario: An unknown token is refused
    When an agent uses the access token "dentest_pat_guess" to list my projects
    Then they are denied access

  Scenario: Closing the account revokes its access tokens
    Given I am signed in as Alice
    When I want to close my account
    And an agent uses the access token "dentest_pat_alice" to list my projects
    Then they are denied access

  Scenario: Using a token is remembered
    Given I am signed in as Alice
    When an agent uses the access token "dentest_pat_alice" to list my projects
    And I want to list my access tokens
    Then the access token "Alice's agent" was used moments ago
    And the access token "Alice's reader" was never used

  Scenario: The agent follows a feature
    Given the agent Robot follows the feature "Sign up" with the access token "dentest_pat_alice_reader"
    Then Robot sees the feature with:
      | title | Sign up |

  Scenario: An agent with an expired token cannot follow a feature
    Given Alice has the access token "dentest_pat_old" named "Old agent", to read, that expired 5 minutes ago
    And the agent Robot follows the feature "Sign up" with the access token "dentest_pat_old"
    Then Robot cannot follow the feature because they are not allowed to read the project
